//! The WebDAV account: what is saved and what is refused before any network.

use super::*;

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
fn password_is_never_written() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    let _ = session.connect("geheim-1234", b"");

    for entry in walk(dir.path()) {
        let text = std::fs::read(&entry).unwrap_or_default();
        let found = text.windows(11).any(|w| w == b"geheim-1234");
        assert!(!found, "password in {entry:?}");
    }
}

/// Every file below `root`.
fn walk(root: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return files;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path));
            continue;
        }
        files.push(path);
    }
    files
}
