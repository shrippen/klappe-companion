//! Nextcloud's browser login: starts beside the pages, polls until the person has granted
//! access, and hands the app password to the page once.
//!
//! ```text
//! page ─startNextcloudLogin─▶ thread: NextcloudLogin::start ─▶ nextcloudLoginPage(url)
//!                                     poll every 2 s ...
//! page ─cancelNextcloudLogin─▶ flag ─▶ thread ends, a late answer is dropped
//!                                     granted ─▶ set_account(url, user)
//!                                              ─▶ nextcloudLoginGranted(password)
//!                                     else    ─▶ nextcloudLoginFailed(key)
//! ```

use core::pin::Pin;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use cxx_qt::Threading;
use cxx_qt_lib::QString;

use companion_services::{Granted, NextcloudLogin};

use super::qobject::Shell;
use crate::call::NOT_OPEN_KEY;
use crate::session;

/// Time between two polls.
const POLL_EVERY: Duration = Duration::from_secs(2);
/// Nextcloud forgets a login after 20 minutes.
const GIVE_UP_AFTER: Duration = Duration::from_secs(20 * 60);
const TIMEOUT_KEY: &str = "ui.error.login_timeout";

/// The flag of one login: set when it is cancelled.
type Token = Arc<AtomicBool>;

thread_local! {
    /// The login that may still answer; only the Qt thread reads it.
    static RUNNING: RefCell<Option<Token>> = const { RefCell::new(None) };
}

/// Starts a login unless one is running.
fn begin() -> Option<Token> {
    RUNNING.with_borrow_mut(|running| {
        if running.is_some() {
            return None;
        }

        let token = Token::default();
        *running = Some(token.clone());
        Some(token)
    })
}

/// Cancels the running login: its thread ends, its answer is dropped.
fn cancel() {
    RUNNING.with_borrow_mut(|running| {
        if let Some(token) = running.take() {
            token.store(true, Ordering::Relaxed);
        }
    });
}

/// Takes the answer of `token`'s login: `false` when it was cancelled meanwhile. Frees the
/// place for the next login.
fn answered(token: &Token) -> bool {
    if token.load(Ordering::Relaxed) {
        return false;
    }

    RUNNING.with_borrow_mut(|running| *running = None);
    true
}

/// How the wait for the grant ended.
#[derive(Debug, PartialEq, Eq)]
enum Ended<T> {
    Granted(T),
    Cancelled,
    Failed(&'static str),
    TimedOut,
}

/// Calls `poll` every `every` until it grants, fails, `token` is set or `limit` has passed.
fn wait_for<T>(
    token: &Token,
    every: Duration,
    limit: Duration,
    mut poll: impl FnMut() -> Result<Option<T>, &'static str>,
) -> Ended<T> {
    let start = Instant::now();
    loop {
        thread::sleep(every);
        if token.load(Ordering::Relaxed) {
            return Ended::Cancelled;
        }

        match poll() {
            Ok(Some(granted)) => return Ended::Granted(granted),
            Ok(None) => {}
            Err(key) => return Ended::Failed(key),
        }
        if start.elapsed() >= limit {
            return Ended::TimedOut;
        }
    }
}

impl Shell {
    /// Begins the login at `server` on a thread of its own.
    pub(super) fn start_nextcloud_login(
        mut self: Pin<&mut Self>,
        server: &QString,
        certificates: &QString,
    ) {
        let Some(token) = begin() else {
            return;
        };
        let check = session::with(|session| match session {
            Some(session) => session
                .account()
                .map(|account| account.certificates)
                .map_err(|e| e.key()),
            None => Err(NOT_OPEN_KEY),
        });
        let check = match check {
            Ok(check) => check,
            Err(key) => {
                answered(&token);
                self.as_mut().nextcloud_login_failed(QString::from(key));
                return;
            }
        };

        let server = server.to_string();
        let roots = certificates.to_string();
        let qt = self.qt_thread();
        thread::spawn(move || {
            let login = match NextcloudLogin::start(&server, roots.as_bytes(), check) {
                Ok(login) => login,
                Err(e) => {
                    eprintln!("nextcloud login failed to start: {e}");
                    let key = e.key();
                    // Fails only when the object is gone, and then nobody waits.
                    let _ = qt.queue(move |shell| shell.login_ended(&token, Err(key)));
                    return;
                }
            };

            let url = login.browser_url().to_string();
            let shown = token.clone();
            let _ = qt.queue(move |shell| {
                if !shown.load(Ordering::Relaxed) {
                    shell.nextcloud_login_page(QString::from(url.as_str()));
                }
            });

            let ended = wait_for(&token, POLL_EVERY, GIVE_UP_AFTER, || {
                login.poll().map_err(|e| {
                    eprintln!("nextcloud login failed: {e}");
                    e.key()
                })
            });
            let result = match ended {
                Ended::Granted(granted) => Ok(granted),
                Ended::Cancelled => return,
                Ended::Failed(key) => Err(key),
                Ended::TimedOut => Err(TIMEOUT_KEY),
            };
            let _ = qt.queue(move |shell| shell.login_ended(&token, result));
        });
    }

    /// Stops waiting: the grant, if it comes, is dropped.
    pub(super) fn cancel_nextcloud_login(self: Pin<&mut Self>) {
        cancel();
    }

    /// Saves address and user of a grant and hands the password over; else names the failure.
    fn login_ended(mut self: Pin<&mut Self>, token: &Token, result: Result<Granted, &str>) {
        if !answered(token) {
            return;
        }

        let saved = result.and_then(|granted| {
            session::with(|session| match session {
                Some(session) => session
                    .set_account(&granted.url, &granted.user)
                    .map_err(|e| e.key()),
                None => Err(NOT_OPEN_KEY),
            })
            .map(|()| granted.password)
        });
        match saved {
            Ok(password) => self
                .as_mut()
                .nextcloud_login_granted(QString::from(password.as_str())),
            Err(key) => self.as_mut().nextcloud_login_failed(QString::from(key)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: Duration = Duration::from_millis(1);
    const LIMIT: Duration = Duration::from_millis(50);

    #[test]
    fn only_one_login_runs_at_a_time() {
        let first = begin();

        assert!(first.is_some());
        assert!(begin().is_none());
        assert!(answered(&first.unwrap()));
        assert!(begin().is_some());
    }

    #[test]
    fn an_answer_after_a_cancel_is_dropped() {
        let token = begin().unwrap();

        cancel();

        assert!(!answered(&token));
        // The place is free again: a new login may start.
        assert!(begin().is_some());
    }

    #[test]
    fn a_dropped_answer_does_not_free_the_next_login() {
        let old = begin().unwrap();
        cancel();
        let new = begin().unwrap();

        assert!(!answered(&old));

        assert!(begin().is_none(), "the new login still runs");
        assert!(answered(&new));
    }

    #[test]
    fn the_wait_ends_with_the_grant() {
        let token = Token::default();
        let mut calls = 0;

        let ended = wait_for(&token, TICK, LIMIT, || {
            calls += 1;
            Ok((calls == 3).then_some("granted"))
        });

        assert_eq!(ended, Ended::Granted("granted"));
        assert_eq!(calls, 3);
    }

    #[test]
    fn the_wait_ends_with_a_failure() {
        let ended = wait_for::<()>(&Token::default(), TICK, LIMIT, || Err("ui.error.network"));

        assert_eq!(ended, Ended::Failed("ui.error.network"));
    }

    #[test]
    fn the_wait_gives_up_after_the_limit() {
        let ended = wait_for::<()>(&Token::default(), TICK, LIMIT, || Ok(None));

        assert_eq!(ended, Ended::TimedOut);
    }

    #[test]
    fn the_wait_stops_when_cancelled() {
        let token = Token::default();
        token.store(true, Ordering::Relaxed);

        let ended = wait_for::<()>(&token, TICK, LIMIT, || panic!("polled after the cancel"));

        assert_eq!(ended, Ended::Cancelled);
    }
}
