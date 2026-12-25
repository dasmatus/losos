use super::*;
use crate::cloud::collab::room::{Access, MAX_TEXT};
use crate::cloud::collab::store::MemStore;

fn hub(store: &Arc<MemStore>, dir: &Path) -> Arc<Hub> {
    Hub::with_timing(
        store.clone() as Arc<dyn CollabStore>,
        dir.to_path_buf(),
        Duration::from_millis(20),
        Duration::from_millis(200),
    )
}

async fn settle() {
    tokio::time::sleep(Duration::from_millis(250)).await;
}

#[tokio::test]
async fn typing_is_written_back_to_the_file() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let id = store.add("alice", None, "notes.md", Some(b"# Notes\n"));
    let hub = hub(&store, &dir);
    let doc = hub.open(DocKey::File(id)).await.unwrap();
    let (_p, _rx) = doc.room.join(Access::Write);
    doc.room.replace_text("# Notes\nfirst line\n");
    settle().await;
    assert_eq!(store.content(id), "# Notes\nfirst line\n");
}

#[tokio::test]
async fn an_outside_write_reaches_the_open_document() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let id = store.add("alice", None, "notes.md", Some(b"a\nb\n"));
    let hub = hub(&store, &dir);
    let doc = hub.open(DocKey::File(id)).await.unwrap();
    let (_p, _rx) = doc.room.join(Access::Write);
    doc.room.replace_text("a\nb\nc\n");
    // The phone app uploads a version made from the old file before the
    // write-back went out.
    let etag = store.overwrite(id, b"A\nb\n");
    hub.file_changed(id, &etag);
    settle().await;
    assert_eq!(doc.room.text(), "A\nb\nc\n");
    assert_eq!(store.content(id), "A\nb\nc\n");
}

#[tokio::test]
async fn the_document_keeps_its_identity_across_a_restart() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let id = store.add("alice", None, "notes.md", Some(b"hello\n"));
    let first = hub(&store, &dir);
    let doc = first.open(DocKey::File(id)).await.unwrap();
    let copy = Room::new();
    let (p, mut rx) = doc.room.join(Access::Write);
    let (q, mut crx) = copy.join(Access::Write);
    // Bring the other box's copy up to date.
    for _ in 0..3 {
        while let Ok(m) = rx.try_recv() {
            copy.receive(q, &m).unwrap();
        }
        while let Ok(m) = crx.try_recv() {
            doc.room.receive(p, &m).unwrap();
        }
    }
    doc.room.leave(p);
    settle().await;
    drop(doc);
    drop(first);
    // The box restarts; the copy reconnects with what it knew.
    let second = hub(&store, &dir);
    let doc = second.open(DocKey::File(id)).await.unwrap();
    let (p, mut rx) = doc.room.join(Access::Write);
    let (q, mut crx) = copy.join(Access::Write);
    for _ in 0..3 {
        while let Ok(m) = rx.try_recv() {
            copy.receive(q, &m).unwrap();
        }
        while let Ok(m) = crx.try_recv() {
            doc.room.receive(p, &m).unwrap();
        }
    }
    // One copy of the text, not two.
    assert_eq!(doc.room.text(), "hello\n");
    assert_eq!(copy.text(), "hello\n");
}

#[tokio::test]
async fn a_write_while_closed_is_merged_on_open() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let id = store.add("alice", None, "n.txt", Some(b"one\n"));
    let h = hub(&store, &dir);
    let doc = h.open(DocKey::File(id)).await.unwrap();
    doc.room.replace_text("one\ntwo\n");
    settle().await;
    drop(doc);
    // The idle timer is 200 ms; a busy test runner can be late by more
    // than one settle, so wait for the close rather than for a fixed time.
    let mut waited = 0;
    while h.get(&DocKey::File(id)).is_some() && waited < 50 {
        settle().await;
        waited += 1;
    }
    assert!(h.get(&DocKey::File(id)).is_none(), "closed when idle");
    store.overwrite(id, b"zero\none\n");
    let doc = h.open(DocKey::File(id)).await.unwrap();
    doc.room.replace_text("zero\none\nthree\n");
    settle().await;
    drop(doc);
    settle().await;
    // The close is a timer and a write on a blocking thread, so a busy
    // runner can still hold the room here; reopening it then would read
    // the room, not the file written below.
    for _ in 0..40 {
        if h.get(&DocKey::File(id)).is_none() {
            break;
        }
        settle().await;
    }
    assert!(h.get(&DocKey::File(id)).is_none(), "closed when idle");
    // Typed while the file was edited elsewhere and nobody had it open.
    let mut text = std::fs::read(dir.join(format!("f{id}.ydoc"))).unwrap();
    let typed = Room::from_state(&text).unwrap();
    typed.replace_text("zero\none\nthree\nfour\n");
    text = typed.encode_state();
    std::fs::write(dir.join(format!("f{id}.ydoc")), text).unwrap();
    store.overwrite(id, b"ZERO\none\nthree\n");
    let doc = h.open(DocKey::File(id)).await.unwrap();
    assert_eq!(doc.room.text(), "ZERO\none\nthree\nfour\n");
    settle().await;
    assert_eq!(store.content(id), "ZERO\none\nthree\nfour\n");
}

#[tokio::test]
async fn only_text_opens() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let bin = store.add("alice", None, "x.bin", Some(&[0xff, 0xfe, 0x00]));
    let folder = store.add("alice", None, "docs", None);
    let big = store.add("alice", None, "big.txt", Some(&vec![b'x'; MAX_TEXT + 1]));
    let h = hub(&store, &dir);
    assert!(matches!(
        h.open(DocKey::File(bin)).await,
        Err(OpenError::No(Unopenable::NotText))
    ));
    assert!(matches!(
        h.open(DocKey::File(folder)).await,
        Err(OpenError::No(Unopenable::Folder))
    ));
    assert!(matches!(
        h.open(DocKey::File(big)).await,
        Err(OpenError::No(Unopenable::TooLarge))
    ));
    assert!(matches!(
        h.open(DocKey::File(999)).await,
        Err(OpenError::No(Unopenable::NotFound))
    ));
    assert!(matches!(
        h.open(DocKey::Copy("../x".into(), 1)).await,
        Err(OpenError::No(Unopenable::BadKey))
    ));
}

#[tokio::test]
async fn a_packed_document_is_held_to_its_text_not_its_pictures() {
    let (dir, store) = (tempdir(), Arc::new(MemStore::new()));
    let paper = store.add("alice", None, "talk.paperx", Some(b"# Talk\n"));
    store.report_size(paper, MAX_TEXT as u64 + 1);
    let doc = hub(&store, &dir).open(DocKey::File(paper)).await;
    assert_eq!(doc.ok().map(|d| d.room.text()), Some("# Talk\n".into()));
}

#[tokio::test]
async fn a_copy_keeps_its_state_with_no_file() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let h = hub(&store, &dir);
    let key = DocKey::Copy("abc123".into(), 7);
    let doc = h.open(key.clone()).await.unwrap();
    doc.room.replace_text("typed offline\n");
    settle().await;
    drop(doc);
    settle().await;
    let doc = h.open(key).await.unwrap();
    assert_eq!(doc.room.text(), "typed offline\n");
}

fn tempdir() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "losos-collab-{}-{}",
        std::process::id(),
        rand::random::<u64>()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
