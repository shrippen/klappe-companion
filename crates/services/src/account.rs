//! The WebDAV account for the sync with Klappe (LF-70): address and user in `konto.yaml`,
//! never in a backup or export. The password lives in the system's keystore; the platform
//! reads it, the page hands it in per connection, and it stays in memory only.
//!
//! ```text
//! page ──password, certificates──▶ Session::connect ──▶ Connection ──▶ companion_remote
//!                                    (konto.yaml)        (runs beside the pages)
//! ```

use companion_remote::{Client, RemoteError};
use serde::{Deserialize, Serialize};

use crate::error::ServiceError;
use crate::session::Session;

/// Name of the account's document in the data folder.
const DOC: &str = "konto";
const HTTPS: &str = "https://";

/// Where and as whom the device logs in. Empty fields: no account yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    /// The WebDAV address, e.g. `https://cloud.example/remote.php/dav/files/anna/`.
    pub url: String,
    pub user: String,
}

/// A connection to the account, ready to use on another thread: it holds no session.
#[derive(Debug)]
pub struct Connection {
    client: Client,
}

impl Session {
    /// The account as saved; the default when none was.
    pub fn account(&self) -> Result<Account, ServiceError> {
        Ok(self.store().load(DOC)?.unwrap_or_default())
    }

    /// Saves address and user. Only an `https://` address is taken.
    pub fn set_account(&mut self, url: &str, user: &str) -> Result<(), ServiceError> {
        let url = url.trim();
        if !url.starts_with(HTTPS) {
            return Err(RemoteError::Address(url.to_string()).into());
        }

        let account = Account {
            url: url.to_string(),
            user: user.trim().to_string(),
        };
        self.store().save(DOC, &account)?;
        Ok(())
    }

    /// A connection with the saved account, the password from the keystore and the
    /// certificates the platform trusts (PEM).
    pub fn connect(&self, password: &str, roots_pem: &[u8]) -> Result<Connection, ServiceError> {
        let account = self.account()?;
        let login = companion_remote::Account {
            url: account.url,
            user: account.user,
            password: password.to_string(),
        };
        let client = Client::new(&login, roots_pem)?;
        Ok(Connection { client })
    }
}

impl Connection {
    /// Logs in and lists the account's folder: fine when the server answers as WebDAV there.
    pub fn check(&self) -> Result<(), ServiceError> {
        match self.client.list("")? {
            Some(_) => Ok(()),
            None => Err(ServiceError::NoFolder),
        }
    }
}
