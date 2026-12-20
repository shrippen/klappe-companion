//! The WebDAV account for the sync with Klappe (LF-70), one per project: address, user and the
//! certificate check (debug builds may turn it off) in `konten.yaml`, never in a backup or
//! export. The password lives in the system's keystore, under an entry of its own per project;
//! the platform reads it, the page hands it in per connection, and it stays in memory only.
//!
//! ```text
//! page ──password, certificates──▶ Session::connect ──▶ Connection ──▶ klappe_remote
//!                                    (konten.yaml)        (runs beside the pages)
//! ```

use std::collections::BTreeMap;
use std::fmt;

use klappe_remote::{Client, Entry, EntryKind, Login, RemoteError, Trust};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::memo::{self, Memo};
use crate::session::Session;

const HTTPS: &str = "https://";
/// A Klappe project is a folder named `<name>.klappe` (Klappe's `FORMAT.md`).
const PROJECT_SUFFIX: &str = ".klappe";
/// The file every Klappe project holds, whatever its folder is called (Klappe's `FORMAT.md`).
const PROJECT_FILE: &str = "projekt.toml";
/// A debug build may turn the certificate check off; a release build never.
const DEBUG_BUILD: bool = cfg!(debug_assertions);

/// How the server's certificate is checked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// Against the roots the platform trusts.
    #[default]
    Roots,
    /// Not at all, for a test server with a self-signed certificate. A release build reads it
    /// as `Roots`.
    Off,
}

/// Where and as whom the device logs in. Empty fields: no account yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    /// The WebDAV address, e.g. `https://cloud.example/remote.php/dav/files/anna/`.
    pub url: String,
    pub user: String,
    pub certificates: Check,
}

/// The account of each project, by project id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Accounts {
    projects: BTreeMap<Uuid, Account>,
    /// The keystore names of passwords that are to go, as their projects left the phone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    gone_secrets: Vec<String>,
}

impl Memo for Accounts {
    const DOC: &'static str = "konten";
}

/// The account of another project that this project may take over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountOffer {
    pub project: Uuid,
    /// The project's name, as the page shows it.
    pub name: String,
    pub url: String,
    pub user: String,
    /// The keystore entry of its password, which the page copies for this project.
    pub secret_key: String,
}

/// The account as the page shows it, with the name of its password in the keystore.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountView {
    pub url: String,
    pub user: String,
    /// Bound to address and user: a changed address finds no password, so a kept one never
    /// goes to another server.
    pub secret_key: String,
    pub certificates: Check,
    /// The page offers to turn the certificate check off.
    pub debug: bool,
    /// The accounts of other projects, offered while this project has none.
    pub offers: Vec<AccountOffer>,
}

/// A subfolder of the account as the folder picker shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderEntry {
    pub name: String,
    /// Relative to the account, `/`-separated: what the Klappe link takes.
    pub path: String,
    /// A Klappe project (`<name>.klappe`), to be picked rather than opened.
    pub project: bool,
}

/// A folder of the account as the folder picker shows it: its subfolders, and whether it is a
/// Klappe project itself (it holds `projekt.toml`), to be picked as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listing {
    pub folders: Vec<FolderEntry>,
    pub project: bool,
}

/// A connection to the account, ready to use on another thread: it holds no session.
#[derive(Debug)]
pub struct Connection {
    client: Client,
}

/// A Nextcloud login begun on the server, waiting for the person in the browser. It holds no
/// session, so it can poll on another thread.
#[derive(Debug)]
pub struct NextcloudLogin(Login);

/// What the person granted in the browser: address and user for the session, the app
/// password for the keystore.
#[derive(Clone, PartialEq, Eq)]
pub struct Granted {
    pub url: String,
    pub user: String,
    pub password: String,
}

/// Never prints the password, so no log or error message can carry it.
impl fmt::Debug for Granted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Granted")
            .field("url", &self.url)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// The keystore entry of a project's password. Bound to project, address and user: a changed
/// address finds no password, so a kept one never goes to another server.
fn secret_key(project: Uuid, account: &Account) -> String {
    format!("webdav {project} {} {}", account.user, account.url)
}

impl Session {
    fn accounts(&self) -> Accounts {
        memo::read_or_default(self.store())
    }

    /// Their passwords are in the system's keystore: the shell has the platform delete them
    /// (`gone_secrets`), and their names stay here until that is done.
    pub(crate) fn forget_accounts(&self, ids: &[Uuid]) -> Result<(), ServiceError> {
        memo::change(self.store(), |accounts: &mut Accounts| {
            for id in ids {
                if let Some(account) = accounts.projects.remove(id) {
                    accounts.gone_secrets.push(secret_key(*id, &account));
                }
            }
        })
    }

    /// The keystore names of the passwords of projects that left the phone.
    pub fn gone_secrets(&self) -> Vec<String> {
        self.accounts().gone_secrets
    }

    /// The keystore holds the password `key` no longer.
    pub fn secret_gone(&mut self, key: &str) -> Result<(), ServiceError> {
        if !self.gone_secrets().iter().any(|k| k == key) {
            return Ok(());
        }

        memo::change(self.store(), |accounts: &mut Accounts| {
            accounts.gone_secrets.retain(|k| k != key);
        })
    }

    /// The account entry of the project shown and the project that holds it (a join may put
    /// it under an older one).
    fn account_entry(&self) -> Result<Option<(Uuid, Account)>, ServiceError> {
        let Some(project) = self.current() else {
            return Ok(None);
        };
        let accounts = self.accounts();

        Ok(self
            .entry_of(&accounts.projects, project)
            .map(|(id, account)| (*id, account.clone())))
    }

    /// The account of the project shown as saved; the default when none was.
    pub fn account(&self) -> Result<Account, ServiceError> {
        Ok(self.account_entry()?.map(|(_, a)| a).unwrap_or_default())
    }

    /// The account of the project shown and the keystore name of its password.
    pub fn account_view(&self) -> Result<AccountView, ServiceError> {
        let holder = self.account_entry()?.map(|(id, _)| id).or(self.current());
        let account = self.account()?;
        let offers = if account.url.is_empty() {
            self.account_offers()?
        } else {
            Vec::new()
        };

        Ok(AccountView {
            secret_key: holder
                .map(|id| secret_key(id, &account))
                .unwrap_or_default(),
            url: account.url,
            user: account.user,
            certificates: account.certificates,
            debug: DEBUG_BUILD,
            offers,
        })
    }

    /// The accounts of the other shown projects, in the order the projects are listed.
    fn account_offers(&self) -> Result<Vec<AccountOffer>, ServiceError> {
        let accounts = self.accounts();
        let mut offers = Vec::new();
        for project in self.ordered() {
            if Some(project.id) == self.current() {
                continue;
            }
            let Some((holder, account)) = self.entry_of(&accounts.projects, project.id) else {
                continue;
            };
            if account.url.is_empty() {
                continue;
            }
            offers.push(AccountOffer {
                project: project.id,
                name: project.name.v.clone(),
                url: account.url.clone(),
                user: account.user.clone(),
                secret_key: secret_key(*holder, account),
            });
        }

        Ok(offers)
    }

    /// The keystore name of the password when a sync is due at start: an account with an
    /// address, and the project shown linked to a Klappe folder. `None` otherwise.
    pub fn start_sync_key(&self) -> Result<Option<String>, ServiceError> {
        let view = self.account_view()?;
        if view.url.is_empty() || self.klappe_link()?.is_none() {
            return Ok(None);
        }

        Ok(Some(view.secret_key))
    }

    /// Saves `change` of the account of the project shown, under the project that holds it.
    fn change_account(
        &mut self,
        change: impl FnOnce(Account) -> Result<Account, ServiceError>,
    ) -> Result<(), ServiceError> {
        let current = self.current().ok_or(ServiceError::NoProject)?;
        let mut accounts = self.accounts();
        let (holder, account) = self
            .entry_of(&accounts.projects, current)
            .map_or((current, Account::default()), |(id, a)| (*id, a.clone()));

        let account = change(account)?;
        // Back from a backup with the same account: its password is not to go any more.
        let key = secret_key(holder, &account);
        accounts.gone_secrets.retain(|k| *k != key);
        accounts.projects.insert(holder, account);
        memo::write(self.store(), &accounts)?;
        Ok(())
    }

    /// Saves address and user. Only an `https://` address is taken.
    pub fn set_account(&mut self, url: &str, user: &str) -> Result<(), ServiceError> {
        let url = url.trim();
        if url.is_empty() {
            return Err(ServiceError::NoAddress);
        }
        if !url.starts_with(HTTPS) {
            return Err(RemoteError::Address(url.to_string()).into());
        }

        self.change_account(|account| {
            Ok(Account {
                url: url.to_string(),
                user: user.trim().to_string(),
                ..account
            })
        })
    }

    /// Checks the server's certificate (`roots`) or not (`off`, debug builds only).
    pub fn set_certificates(&mut self, name: &str) -> Result<(), ServiceError> {
        let certificates = match name {
            "roots" => Check::Roots,
            "off" if DEBUG_BUILD => Check::Off,
            _ => {
                return Err(ServiceError::Unknown {
                    what: "certificate check",
                    name: name.to_string(),
                })
            }
        };

        self.change_account(|account| {
            Ok(Account {
                certificates,
                ..account
            })
        })
    }

    /// Takes over address, user and certificate check of the account of `from`, another
    /// shown project. The page copies the password for this project.
    pub fn adopt_account(&mut self, from: Uuid) -> Result<(), ServiceError> {
        let accounts = self.accounts();
        let taken = self
            .entry_of(&accounts.projects, from)
            .filter(|_| self.is_shown(from) && Some(from) != self.current())
            .map(|(_, account)| account.clone())
            .filter(|account| !account.url.is_empty())
            .ok_or(ServiceError::NoProject)?;

        self.change_account(|_| Ok(taken))
    }

    /// Removes the account of the project shown; the others keep theirs. The page deletes
    /// the password entry of `account_view().secret_key` before.
    pub fn clear_account(&mut self) -> Result<(), ServiceError> {
        let current = self.current().ok_or(ServiceError::NoProject)?;
        let mut accounts = self.accounts();
        let Some(holder) = self
            .entry_of(&accounts.projects, current)
            .map(|(id, _)| *id)
        else {
            return Ok(());
        };

        accounts.projects.remove(&holder);
        memo::write(self.store(), &accounts)?;
        Ok(())
    }

    /// A connection with the saved account, the password from the keystore and the
    /// certificates the platform trusts (PEM).
    pub fn connect(&self, password: &str, roots_pem: &[u8]) -> Result<Connection, ServiceError> {
        let account = self.account()?;
        let login = klappe_remote::Account {
            url: account.url,
            user: account.user,
            password: password.to_string(),
        };
        let client = Client::new(&login, roots_pem, trust(account.certificates))?;
        Ok(Connection { client })
    }
}

/// What the client accepts: off only counts in a debug build.
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn trust(check: Check) -> Trust {
    #[cfg(debug_assertions)]
    if check == Check::Off {
        return Trust::Any;
    }

    Trust::Roots
}

impl NextcloudLogin {
    /// Asks `server` (`cloud.example`) to begin a login, trusting `roots_pem` (PEM) as
    /// `connect` does; `saved` is the saved account, whose certificate check counts. Only HTTPS.
    pub fn start(server: &str, roots_pem: &[u8], saved: &Account) -> Result<Self, ServiceError> {
        Ok(Self(Login::start(
            server,
            roots_pem,
            trust(saved.certificates),
        )?))
    }

    /// The page to open in the browser, always `https://`.
    pub fn browser_url(&self) -> &str {
        self.0.browser_url()
    }

    /// The grant once the person has given access; `None` until then.
    pub fn poll(&self) -> Result<Option<Granted>, ServiceError> {
        let Some(account) = self.0.poll()? else {
            return Ok(None);
        };

        Ok(Some(Granted {
            url: account.url,
            user: account.user,
            password: account.password,
        }))
    }
}

impl Connection {
    pub(crate) fn client(&self) -> &Client {
        &self.client
    }

    /// Logs in and lists the account's folder: fine when the server answers as WebDAV there.
    pub fn check(&self) -> Result<(), ServiceError> {
        match self.client.list("")? {
            Some(_) => Ok(()),
            None => Err(ServiceError::NoFolder),
        }
    }

    /// `check` as the page needs it: the key of the failure's text, empty for none. The
    /// detail goes to the log.
    pub fn check_key(&self) -> &'static str {
        match self.check() {
            Ok(()) => "",
            Err(e) => {
                eprintln!("account check failed: {e}");
                e.key()
            }
        }
    }

    /// The subfolders of `path` (relative to the account, empty for its root), by name.
    pub fn folders(&self, path: &str) -> Result<Listing, ServiceError> {
        let listed = self.client.list(path.trim_matches('/'))?;
        folders_of(path, listed)
    }

    /// `folders` as the page needs it: a failure as the key of its text; the detail goes to
    /// the log.
    pub fn folders_key(&self, path: &str) -> Result<Listing, &'static str> {
        self.folders(path).map_err(|e| {
            eprintln!("listing folders failed: {e}");
            e.key()
        })
    }
}

/// The subfolders among the `listed` entries of the folder `parent`, by name, and whether
/// `parent` is a project; `None`: the server has no such folder.
pub(crate) fn folders_of(
    parent: &str,
    listed: Option<Vec<Entry>>,
) -> Result<Listing, ServiceError> {
    let entries = listed.ok_or(ServiceError::NoFolder)?;
    let project = entries
        .iter()
        .any(|e| e.kind == EntryKind::File && e.name == PROJECT_FILE);
    let parent = parent.trim_matches('/');
    let mut folders: Vec<FolderEntry> = entries
        .into_iter()
        .filter(|e| e.kind == EntryKind::Folder)
        .map(|e| FolderEntry {
            path: if parent.is_empty() {
                e.name.clone()
            } else {
                format!("{parent}/{}", e.name)
            },
            project: e.name.ends_with(PROJECT_SUFFIX),
            name: e.name,
        })
        .collect();
    folders.sort_by_key(|f| reading_key(&f.name));
    Ok(Listing { folders, project })
}

/// How a reader orders names: case aside, an umlaut with its vowel (`Übungen` beside `Uhr`,
/// not after `Zeug`), `ß` as `ss`.
fn reading_key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| match c {
            'ä' => "a".to_string(),
            'ö' => "o".to_string(),
            'ü' => "u".to_string(),
            'ß' => "ss".to_string(),
            other => other.to_string(),
        })
        .collect()
}
