//! The WebDAV account: what is saved and what is refused before any network.

use super::*;
use crate::ServiceError;
use crate::Session;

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
fn password_key_follows_address_and_user() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://a.example/dav/", "anna")
        .unwrap();
    let first = session.account_view().unwrap().secret_key;

    session
        .set_account("https://b.example/dav/", "anna")
        .unwrap();
    let other_host = session.account_view().unwrap().secret_key;
    session
        .set_account("https://b.example/dav/", "ben")
        .unwrap();
    let other_user = session.account_view().unwrap().secret_key;

    assert_ne!(first, other_host);
    assert_ne!(other_host, other_user);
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
fn certificate_check_is_off_only_in_a_debug_build() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    let off = session.set_certificates("off");

    if cfg!(debug_assertions) {
        assert!(off.is_ok());
        assert_eq!(
            session.account().unwrap().certificates,
            crate::account::Check::Off
        );
        assert!(session.account_view().unwrap().debug);
    } else {
        assert!(off.is_err());
        assert_eq!(
            session.account().unwrap().certificates,
            crate::account::Check::Roots
        );
    }
}

#[test]
fn saving_the_account_keeps_the_certificate_check() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    if !cfg!(debug_assertions) {
        return;
    }
    session.set_certificates("off").unwrap();

    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    assert_eq!(
        session.account().unwrap().certificates,
        crate::account::Check::Off
    );
}

#[test]
fn without_the_check_no_certificates_are_needed() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    if !cfg!(debug_assertions) {
        return;
    }
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();
    session.set_certificates("off").unwrap();

    assert!(session.connect("geheim", b"").is_ok());
}

#[test]
fn remote_failures_have_their_texts() {
    use klappe_remote::RemoteError;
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

#[test]
fn no_start_sync_without_account() {
    let dir = TempDir::new().unwrap();
    let session = super::klappe::linked(&dir);

    assert_eq!(session.start_sync_key().unwrap(), None);
}

#[test]
fn no_start_sync_without_link() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    assert_eq!(session.start_sync_key().unwrap(), None);
}

#[test]
fn start_sync_names_the_password_of_the_account() {
    let dir = TempDir::new().unwrap();
    let mut session = super::klappe::linked(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    let key = session.start_sync_key().unwrap();

    assert_eq!(key, Some(session.account_view().unwrap().secret_key));
}

fn entry(name: &str, kind: klappe_remote::EntryKind) -> klappe_remote::Entry {
    klappe_remote::Entry {
        name: name.to_string(),
        kind,
        etag: String::new(),
        size: None,
        modified: String::new(),
    }
}

#[test]
fn folders_are_the_subfolders_by_name() {
    use klappe_remote::EntryKind::{File, Folder};
    let entries = vec![
        entry("b", Folder),
        entry("notes.txt", File),
        entry("a", Folder),
    ];

    let folders = crate::account::folders_of("Filme", Some(entries)).unwrap();

    let named: Vec<(&str, &str)> = folders
        .iter()
        .map(|f| (f.name.as_str(), f.path.as_str()))
        .collect();
    assert_eq!(named, [("a", "Filme/a"), ("b", "Filme/b")]);
}

#[test]
fn folders_sort_as_a_reader_reads_names() {
    use klappe_remote::EntryKind::Folder;
    let entries = vec![
        entry("Zeug", Folder),
        entry("archiv", Folder),
        entry("Übungen", Folder),
    ];

    let folders = crate::account::folders_of("", Some(entries)).unwrap();

    let names: Vec<&str> = folders.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["archiv", "Übungen", "Zeug"]);
}

#[test]
fn folder_at_the_root_has_a_plain_path() {
    use klappe_remote::EntryKind::Folder;

    let folders = crate::account::folders_of("", Some(vec![entry("Filme", Folder)])).unwrap();

    assert_eq!(folders[0].path, "Filme");
}

#[test]
fn klappe_suffix_marks_a_project() {
    use klappe_remote::EntryKind::Folder;
    let entries = vec![entry("Wartburg.klappe", Folder), entry("Archiv", Folder)];

    let folders = crate::account::folders_of("/Filme/", Some(entries)).unwrap();

    assert!(!folders[0].project, "Archiv");
    assert!(folders[1].project, "Wartburg.klappe");
    assert_eq!(folders[1].path, "Filme/Wartburg.klappe");
}

#[test]
fn missing_folder_is_an_error() {
    let error = crate::account::folders_of("Filme", None).unwrap_err();

    assert!(matches!(error, ServiceError::NoFolder));
}

#[test]
fn nextcloud_login_refuses_a_plain_http_server() {
    let saved = crate::Account {
        url: String::new(),
        user: String::new(),
        certificates: crate::account::Check::Roots,
    };
    let error = crate::NextcloudLogin::start("http://cloud.example", b"", &saved).unwrap_err();

    assert_eq!(error.key(), "ui.error.account_address");
}

#[test]
fn a_grant_shows_no_password() {
    let granted = crate::Granted {
        url: "https://cloud.example/remote.php/dav/files/anna/".to_string(),
        user: "anna".to_string(),
        password: "geheim-app-passwort".to_string(),
    };

    let shown = format!("{granted:?}");

    assert!(shown.contains("anna"));
    assert!(!shown.contains("geheim"));
}

/// The id of a project just made.
fn made(session: &mut Session, name: &str) -> Uuid {
    match session.add_project(name).unwrap() {
        klappe_datenblatt::Added::New(id) | klappe_datenblatt::Added::Existing(id) => id,
    }
}

#[test]
fn each_project_has_its_own_account_and_password_entry() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    session
        .set_account("https://a.example/dav/", "anna")
        .unwrap();
    let first_key = session.account_view().unwrap().secret_key;
    let second = made(&mut session, "Q");

    assert_eq!(session.account().unwrap(), crate::Account::default());
    session
        .set_account("https://b.example/dav/", "ben")
        .unwrap();
    let second_key = session.account_view().unwrap().secret_key;
    session.open_project(first).unwrap();

    assert_eq!(session.account().unwrap().user, "anna");
    assert_eq!(session.account_view().unwrap().secret_key, first_key);
    assert_ne!(first_key, second_key);
    assert!(second_key.contains(&second.to_string()));
    let again = open(&dir);
    assert_eq!(again.account().unwrap().user, "anna");
}

#[test]
fn clearing_the_account_leaves_the_other_projects_theirs() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    session
        .set_account("https://a.example/dav/", "anna")
        .unwrap();
    made(&mut session, "Q");
    session
        .set_account("https://b.example/dav/", "ben")
        .unwrap();

    session.clear_account().unwrap();

    assert_eq!(session.account().unwrap(), crate::Account::default());
    session.open_project(first).unwrap();
    assert_eq!(session.account().unwrap().user, "anna");
}

#[test]
fn a_project_without_account_is_offered_the_others() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    session
        .set_account("https://a.example/dav/", "anna")
        .unwrap();
    let first_key = session.account_view().unwrap().secret_key;
    assert!(session.account_view().unwrap().offers.is_empty());
    made(&mut session, "Q");

    let offers = session.account_view().unwrap().offers;

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].project, first);
    assert_eq!(offers[0].name, "P");
    assert_eq!(offers[0].user, "anna");
    assert_eq!(offers[0].secret_key, first_key);
}

#[test]
fn adopting_copies_the_account_and_names_an_entry_of_its_own() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    session
        .set_account("https://a.example/dav/", "anna")
        .unwrap();
    let first_key = session.account_view().unwrap().secret_key;
    made(&mut session, "Q");

    session.adopt_account(first).unwrap();

    let view = session.account_view().unwrap();
    assert_eq!(view.url, "https://a.example/dav/");
    assert_eq!(view.user, "anna");
    assert_ne!(view.secret_key, first_key);
    assert!(view.offers.is_empty());
    session.open_project(first).unwrap();
    assert_eq!(session.account_view().unwrap().secret_key, first_key);
}

#[test]
fn adopting_from_a_project_without_account_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    made(&mut session, "Q");

    assert!(session.adopt_account(first).is_err());
    assert!(session.adopt_account(Uuid::new_v4()).is_err());
}

/// The account of before: the file `konto.yaml` of the one-account version.
fn write_old(dir: &TempDir) {
    let data = dir.path().join("data");
    std::fs::write(
        data.join("konto.yaml"),
        "url: https://old.example/dav/\nuser: anna\ncertificates: roots\n",
    )
    .unwrap();
}

#[test]
fn the_move_gives_the_old_account_to_linked_projects_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let linked = session.current().unwrap();
    session.link_klappe("Filme/P.klappe").unwrap();
    let unlinked = made(&mut session, "Q");
    write_old(&dir);

    let moves = session.account_moves().unwrap();

    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].from, "webdav anna https://old.example/dav/");
    assert_eq!(
        moves[0].to,
        [format!("webdav {linked} anna https://old.example/dav/")]
    );
    session.open_project(linked).unwrap();
    assert_eq!(session.account().unwrap().user, "anna");
    session.open_project(unlinked).unwrap();
    assert_eq!(session.account().unwrap(), crate::Account::default());
}

#[test]
fn the_move_ends_once_and_a_second_start_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("Filme/P.klappe").unwrap();
    write_old(&dir);
    let first = session.account_moves().unwrap();
    assert_eq!(first.len(), 1);
    // A start that ended before the passwords were copied offers the same again.
    assert_eq!(session.account_moves().unwrap(), first);

    session.finish_account_moves().unwrap();

    assert!(!dir.path().join("data/konto.yaml").exists());
    assert!(session.account_moves().unwrap().is_empty());
    let mut again = open(&dir);
    assert!(again.account_moves().unwrap().is_empty());
    assert_eq!(again.account().unwrap().user, "anna");
}

#[test]
fn the_move_leaves_a_changed_account_alone() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("Filme/P.klappe").unwrap();
    session
        .set_account("https://new.example/dav/", "ben")
        .unwrap();
    write_old(&dir);

    let moves = session.account_moves().unwrap();

    assert!(moves[0].to.is_empty());
    assert_eq!(session.account().unwrap().user, "ben");
}

#[test]
fn without_an_old_account_there_is_nothing_to_move() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session.account_moves().unwrap().is_empty());
}
