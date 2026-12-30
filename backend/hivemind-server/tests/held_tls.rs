//! A box keeps a paired box's certificate only while it shares its
//! storage, in its own folder beside the objects, and never an oversized one.

use losos_hivemind_server::frames::Frame;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::serve::Boxes;
use losos_hivemind_server::words::Words;

fn cert(chain: usize) -> Frame {
    Frame::Cert {
        name: "home.losos.cfd".into(),
        chain: vec![b'c'; chain],
        key: b"key".to_vec(),
    }
}

#[tokio::test]
async fn only_a_standby_holds_a_certificate() {
    for standby in [true, false] {
        let dir = tempfile::tempdir().expect("dir");
        let index = Index::open(&dir.path().join("index.db"))
            .await
            .expect("index");
        let words = Words::default();
        let boxes = Boxes::build()
            .root(dir.path().join("objects"))
            .index(&index)
            .standby(standby)
            .words(&words)
            .done();
        boxes.handle("home.local", cert(10)).await.expect("cert");
        let held = dir.path().join("tls-held/home.losos.cfd");
        assert_eq!(held.join("key.pem").exists(), standby);
        if standby {
            let from = std::fs::read_to_string(held.join("from")).expect("from");
            assert_eq!(from, "home.local");
            assert!(boxes.handle("home.local", cert(1 << 20)).await.is_err());
        }
    }
}
