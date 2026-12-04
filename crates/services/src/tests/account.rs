//! The WebDAV account: what is saved and what is refused before any network.

use super::*;
use crate::ServiceError;

#[test]
fn account_is_empty_until_saved() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert_eq!(session.account().unwrap(), crate::Account::default());
}

#[test]
fn account_is_saved_trimmed_and_read_again() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    session
        .set_account(" https://cloud.example/dav/ ", " anna ")
        .unwrap();
    let again = open(&dir);

    let account = again.account().unwrap();
    assert_eq!(account.url, "https://cloud.example/dav/");
    assert_eq!(account.user, "anna");
}

#[test]
fn plain_http_address_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let error = session
        .set_account("http://cloud.example/dav/", "anna")
        .unwrap_err();

    assert_eq!(error.key(), "ui.error.account_address");
    assert_eq!(session.account().unwrap(), crate::Account::default());
}

#[test]
fn connection_without_certificates_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    let error = session.connect("geheim", b"").unwrap_err();

    assert_eq!(error.key(), "ui.error.certificates");
}

#[test]
fn remote_failures_have_their_texts() {
    use companion_remote::RemoteError;
    let status = RemoteError::Status {
        method: "GET",
        path: String::new(),
        status: 500,
    };
    let cases = [
        (ServiceError::NoFolder, "ui.error.account_address"),
        (
            RemoteError::Address(String::new()).into(),
            "ui.error.account_address",
        ),
        (RemoteError::NoCertificates.into(), "ui.error.certificates"),
        (RemoteError::Login.into(), "ui.error.login"),
        (status.into(), "ui.error.server"),
        (RemoteError::Answer(String::new()).into(), "ui.error.server"),
    ];

    for (error, key) in cases {
        assert_eq!(error.key(), key, "{error}");
    }
}
