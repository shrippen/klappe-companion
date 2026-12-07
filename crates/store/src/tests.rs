use super::*;
use serde::Deserialize;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Doc {
    name: String,
    takes: u32,
}

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("data"), &dir.path().join("out")).unwrap();
    (dir, store)
}

#[test]
fn missing_document_is_none() {
    let (_dir, store) = store();
    assert_eq!(store.load::<Doc>("vfx").unwrap(), None);
}

#[test]
fn saved_document_loads_back() {
    let (dir, store) = store();
    let doc = Doc {
        name: "Take3".into(),
        takes: 3,
    };

    store.save("vfx", &doc).unwrap();

    assert_eq!(store.load::<Doc>("vfx").unwrap(), Some(doc));
    assert!(!dir.path().join("data/vfx.yaml.tmp").exists());
}

#[test]
fn names_cannot_leave_the_folders() {
    let (_dir, store) = store();
    for name in ["", "../x", "a/b", ".hidden"] {
        assert!(
            matches!(store.save(name, &1), Err(StoreError::Name(_))),
            "{name}"
        );
        assert!(
            matches!(store.put_outbox_new(name, b"x"), Err(StoreError::Name(_))),
            "{name}"
        );
    }
}

#[test]
fn outbox_round_trip() {
    let (_dir, store) = store();
    let path = store.put_outbox_new("export.zip", b"PK").unwrap();

    assert!(path.ends_with("out/export.zip"));
    assert_eq!(store.read_outbox("export.zip").unwrap(), b"PK");
}

#[test]
fn names_lists_the_documents_with_a_prefix_sorted() {
    let (dir, store) = store();
    let doc = Doc {
        name: "x".into(),
        takes: 0,
    };
    for name in ["project-b", "project-a", "prefs", "projectless"] {
        store.save(name, &doc).unwrap();
    }
    std::fs::write(dir.path().join("data/project-c.yaml.tmp"), "half").unwrap();
    store.put_outbox_new("project-out.yaml", b"x").unwrap();

    assert_eq!(store.names("project-").unwrap(), ["project-a", "project-b"]);
    assert!(store.names("none").unwrap().is_empty());
}

#[test]
fn a_new_outbox_file_never_replaces_one() {
    let (_dir, store) = store();

    let a = store.put_outbox_new("b.json", b"1").unwrap();
    let b = store.put_outbox_new("b.json", b"2").unwrap();
    let c = store.put_outbox_new("b.json", b"3").unwrap();

    assert_eq!(a.file_name().unwrap(), "b.json");
    assert_eq!(b.file_name().unwrap(), "b-2.json");
    assert_eq!(c.file_name().unwrap(), "b-3.json");
    assert_eq!(std::fs::read(a).unwrap(), b"1");
}

#[test]
fn safety_copies_are_listed_sorted_and_removed() {
    let (_dir, store) = store();
    assert!(store.auto_names().unwrap().is_empty());

    store.put_auto("b", b"x").unwrap();
    store.put_auto("a", b"x").unwrap();
    assert_eq!(store.auto_names().unwrap(), ["a", "b"]);
    assert!(store.names("").unwrap().is_empty());

    store.remove_auto("a").unwrap();
    store.remove_auto("a").unwrap();
    assert_eq!(store.auto_names().unwrap(), ["b"]);
}

#[test]
fn a_document_is_copied_to_the_safety_folder_byte_for_byte() {
    let (dir, store) = store();
    let bytes = b"schema: 5\nnot: [ours\n";
    std::fs::write(dir.path().join("data/project-x.yaml"), bytes).unwrap();

    store
        .copy_to_auto("project-x", "unreadable-project-x.yaml")
        .unwrap();

    let copy = std::fs::read(dir.path().join("data/auto/unreadable-project-x.yaml")).unwrap();
    assert_eq!(copy, bytes);
    assert_eq!(
        std::fs::read(dir.path().join("data/project-x.yaml")).unwrap(),
        bytes
    );
    assert!(store.copy_to_auto("missing", "m.yaml").is_err());
}

fn files(list: &[(&str, &str)]) -> Vec<(String, Vec<u8>)> {
    list.iter()
        .map(|(path, text)| (path.to_string(), text.as_bytes().to_vec()))
        .collect()
}

#[test]
fn klappe_copy_is_in_use_only_once_kept() {
    let (_dir, store) = store();

    let staged = store
        .stage_klappe(
            "p1",
            &files(&[("projekt.toml", "P"), ("szenen/a.json", "A")]),
        )
        .unwrap();

    assert_eq!(fs::read(staged.join("szenen/a.json")).unwrap(), b"A");
    assert_eq!(store.klappe_dir("p1").unwrap(), None);

    store.keep_klappe("p1").unwrap();

    let copy = store.klappe_dir("p1").unwrap().unwrap();
    assert_eq!(fs::read(copy.join("projekt.toml")).unwrap(), b"P");
    assert!(!staged.exists());
}

#[test]
fn kept_klappe_copy_replaces_the_old_one_whole() {
    let (_dir, store) = store();
    store
        .stage_klappe("p1", &files(&[("alt.toml", "1"), ("projekt.toml", "1")]))
        .unwrap();
    store.keep_klappe("p1").unwrap();

    store
        .stage_klappe("p1", &files(&[("projekt.toml", "2")]))
        .unwrap();
    store.keep_klappe("p1").unwrap();

    let copy = store.klappe_dir("p1").unwrap().unwrap();
    assert_eq!(fs::read(copy.join("projekt.toml")).unwrap(), b"2");
    assert!(
        !copy.join("alt.toml").exists(),
        "a file gone on the server goes here too"
    );
}

#[test]
fn klappe_paths_cannot_leave_the_copy() {
    let (_dir, store) = store();
    for path in [
        "../x",
        "/etc/x",
        "a//b",
        "szenen/../../x",
        ".sicherung/x",
        "a\\b",
    ] {
        let staged = store.stage_klappe("p1", &files(&[(path, "x")]));

        assert!(
            matches!(staged, Err(StoreError::Name(_))),
            "{path:?} was taken"
        );
    }
    assert!(matches!(
        store.stage_klappe("../p", &[]),
        Err(StoreError::Name(_))
    ));
}

#[test]
fn klappe_copy_outlives_a_crash_in_the_swap() {
    let (dir, store) = store();
    store
        .stage_klappe("p1", &files(&[("projekt.toml", "1")]))
        .unwrap();
    store.keep_klappe("p1").unwrap();
    // Ended between moving the copy aside and putting the new one in its place.
    let klappe = dir.path().join("data/klappe");
    fs::rename(klappe.join("p1"), klappe.join("p1.alt")).unwrap();
    store
        .stage_klappe("p1", &files(&[("projekt.toml", "2")]))
        .unwrap();

    let copy = store.klappe_dir("p1").unwrap().unwrap();

    assert_eq!(fs::read(copy.join("projekt.toml")).unwrap(), b"1");

    store.keep_klappe("p1").unwrap();

    let copy = store.klappe_dir("p1").unwrap().unwrap();
    assert_eq!(fs::read(copy.join("projekt.toml")).unwrap(), b"2");
    assert!(!klappe.join("p1.alt").exists());
}

#[test]
fn klappe_fetch_failing_to_write_is_not_left_behind() {
    let (dir, store) = store();

    // `a` is written as a file, so `a/b` cannot be.
    let staged = store.stage_klappe("p1", &files(&[("a", "1"), ("a/b", "2")]));

    assert!(matches!(staged, Err(StoreError::Io { .. })));
    assert!(!dir.path().join("data/klappe/p1.neu").exists());
}

#[test]
fn media_file_moves_from_outbox_into_data() {
    let (dir, store) = store();
    let from = store.put_outbox_new("pick.jpg", b"JPG").unwrap();

    store.keep_media("pick.jpg", "abc.jpg").unwrap();

    // Kept: the outbox file stays until the entry is saved.
    assert!(from.exists());
    store.drop_outbox("pick.jpg").unwrap();
    assert!(!from.exists());
    assert_eq!(store.read_media("abc.jpg").unwrap(), Some(b"JPG".to_vec()));
    let path = store.media_path("abc.jpg").unwrap().unwrap();
    assert!(path.ends_with("data/medien/abc.jpg"));
    assert!(!dir.path().join("data/medien/abc.jpg.tmp").exists());
}

#[test]
fn downloaded_media_is_written_whole_and_named_safely() {
    let (dir, store) = store();

    store.put_media("abc.jpg", b"JPG").unwrap();

    assert_eq!(store.read_media("abc.jpg").unwrap(), Some(b"JPG".to_vec()));
    assert!(!dir.path().join("data/medien/abc.jpg.tmp").exists());
    assert!(matches!(
        store.put_media("../x.jpg", b"x"),
        Err(StoreError::Name(_))
    ));
}

#[test]
fn missing_media_is_none_and_missing_outbox_file_fails() {
    let (_dir, store) = store();

    assert_eq!(store.read_media("no.jpg").unwrap(), None);
    assert_eq!(store.media_path("no.jpg").unwrap(), None);
    assert!(matches!(
        store.keep_media("none.jpg", "x.jpg"),
        Err(StoreError::Io { .. })
    ));
    assert!(store.read_media("none.jpg").unwrap().is_none());
}

#[test]
fn media_names_cannot_leave_the_folder() {
    let (_dir, store) = store();

    assert!(matches!(
        store.keep_media("a.jpg", "../x.jpg"),
        Err(StoreError::Name(_))
    ));
    assert!(matches!(store.read_media("../x"), Err(StoreError::Name(_))));
}

#[test]
fn media_never_counts_as_document_or_safety_copy() {
    let (_dir, store) = store();
    store.put_outbox_new("pick.jpg", b"JPG").unwrap();
    store.keep_media("pick.jpg", "abc.jpg").unwrap();

    assert!(store.names("").unwrap().is_empty());
    assert!(store.auto_names().unwrap().is_empty());
}

#[test]
fn a_kept_media_file_can_be_forgotten_and_gone_files_are_no_error() {
    let (_dir, store) = store();
    store.put_outbox_new("pick.jpg", b"JPG").unwrap();
    store.keep_media("pick.jpg", "abc.jpg").unwrap();

    store.forget_media("abc.jpg").unwrap();

    assert_eq!(store.read_media("abc.jpg").unwrap(), None);
    store.forget_media("abc.jpg").unwrap();
    store.drop_outbox("never.jpg").unwrap();
}
