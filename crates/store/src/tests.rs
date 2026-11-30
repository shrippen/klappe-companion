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
            matches!(store.put_outbox(name, b"x"), Err(StoreError::Name(_))),
            "{name}"
        );
    }
}

#[test]
fn outbox_round_trip() {
    let (_dir, store) = store();
    let path = store.put_outbox("export.zip", b"PK").unwrap();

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
    store.put_outbox("project-out.yaml", b"x").unwrap();

    assert_eq!(store.names("project-").unwrap(), ["project-a", "project-b"]);
    assert!(store.names("none").unwrap().is_empty());
}
