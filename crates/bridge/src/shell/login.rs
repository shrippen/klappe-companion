//! Nextcloud's browser login: starts beside the pages, polls until the person has granted
//! access, and hands the app password to the page once.
//!
//! ```text
//! page ─startNextcloudLogin─▶ thread: NextcloudLogin::start ─▶ nextcloudLoginPage(url)
//!                                     poll every 2 s ...
//! page ─cancelNextcloudLogin─▶ flag ─▶ thread ends, a late answer is dropped
//!                                     granted ─▶ nextcloudLoginGranted(url, user, password)
//!                                                the card saves the account, its page the password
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
/// A lost network may come back: the wait goes on.
const NETWORK_KEY: &str = "ui.error.network";

/// The flag of one login: set when it is cancelled.
type Token = Arc<AtomicBool>;

thread_local! {
    /// The login that may still answer; only the Qt thread reads it.
    static RUNNING: RefCell<Option<Token>> = const { RefCell::new(None) };
}

/// Starts a login; one that still runs is cancelled, so the newest start is the one answered.
fn begin() -> Token {
    RUNNING.with_borrow_mut(|running| {
        if let Some(old) = running.take() {
            old.store(true, Ordering::Relaxed);
        }

        let token = Token::default();
        *running = Some(token.clone());
        token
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

/// Calls `poll` every `every` until it grants, fails (a lost network does not count), `token`
/// is set or `limit` has passed.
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
            Err(NETWORK_KEY) => {}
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
        let token = begin();
        let account = session::with(|session| match session {
            Some(session) => session.account().map_err(|e| e.key()),
            None => Err(NOT_OPEN_KEY),
        });
        let account = match account {
            Ok(account) => account,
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
            let login = match NextcloudLogin::start(&server, roots.as_bytes(), &account) {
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

    /// Hands the grant to the login's card, which saves the account; its page puts the
    /// password in the keystore; else names the failure. Nothing is saved here.
    fn login_ended(mut self: Pin<&mut Self>, token: &Token, result: Result<Granted, &str>) {
        if !answered(token) {
            return;
        }

        match result {
            Ok(granted) => self.as_mut().nextcloud_login_granted(
                QString::from(granted.url.as_str()),
                QString::from(granted.user.as_str()),
                QString::from(granted.password.as_str()),
            ),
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
    fn a_new_start_replaces_the_running_login() {
        let old = begin();
        let new = begin();

        assert!(!answered(&old), "the old login is cancelled");
        assert!(answered(&new));
    }

    #[test]
    fn an_answer_after_a_cancel_is_dropped() {
        let token = begin();

        cancel();

        assert!(!answered(&token));
    }

    #[test]
    fn the_wait_goes_on_after_a_network_error() {
        let mut calls = 0;

        let ended = wait_for(&Token::default(), TICK, LIMIT, || {
            calls += 1;
            if calls < 3 {
                return Err(NETWORK_KEY);
            }
            Ok(Some("granted"))
        });

        assert_eq!(ended, Ended::Granted("granted"));
    }

    #[test]
    fn a_network_error_that_stays_ends_at_the_limit() {
        let ended = wait_for::<()>(&Token::default(), TICK, LIMIT, || Err(NETWORK_KEY));

        assert_eq!(ended, Ended::TimedOut);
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
        let ended = wait_for::<()>(&Token::default(), TICK, LIMIT, || Err("ui.error.login"));

        assert_eq!(ended, Ended::Failed("ui.error.login"));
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
