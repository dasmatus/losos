//! Two boxes over an in-memory link: the handshake, then a lazy fetch
//! of one file from the home box into a candidate's object files.

use losos_hivemind::aes::Aes256Gcm;
use losos_hivemind::hybrid::Signer;
use losos_hivemind::{Hive, Kind, Leaf, MemStore, PersonKey, Scope, Store, Walk};
use losos_hivemind_server::files::FileStore;
use losos_hivemind_server::frames::Frame;
use losos_hivemind_server::link::{Me, Session};
use tokio_tungstenite::tungstenite::protocol::Role;
use tokio_tungstenite::WebSocketStream;

struct Pipe;

impl Pipe {
    async fn pair() -> (
        WebSocketStream<tokio::io::DuplexStream>,
        WebSocketStream<tokio::io::DuplexStream>,
    ) {
        let (a, b) = tokio::io::duplex(1 << 20);
        let a = WebSocketStream::from_raw_socket(a, Role::Client, None).await;
        let b = WebSocketStream::from_raw_socket(b, Role::Server, None).await;
        (a, b)
    }
}

#[tokio::test]
async fn a_candidate_fetches_one_file_over_the_link() {
    let (home_key, cand_key) = (
        Signer::generate().expect("a"),
        Signer::generate().expect("b"),
    );
    let master = [9u8; 32];
    let mut home = Hive {
        key: PersonKey::from_master(&master),
        cipher: Aes256Gcm,
        store: MemStore::default(),
        me: 1,
    };
    let empty = home.empty_tree().expect("root");
    let body = b"the plan, version two".repeat(500);
    let id = home.write_file(&body).expect("write");
    let root = home
        .change(
            &empty,
            &["plan.md"],
            Leaf::Put {
                kind: Kind::File,
                id,
                size: body.len() as u64,
            },
        )
        .expect("change");

    let (ws_cand, ws_home) = Pipe::pair().await;
    let home_pub = home_key.public();
    let cand_pub = cand_key.public();
    let server = tokio::spawn(async move {
        let me = Me {
            name: "home.local",
            signer: &home_key,
        };
        let mut s = Session::answer(
            ws_home,
            &me,
            |n| (n == "cand.local").then(|| cand_pub.clone()),
            [2; 32],
        )
        .await
        .expect("answer");
        while let Ok(Frame::Want { person, ids }) = s.recv().await {
            let objects = ids
                .iter()
                .map(|i| (*i, home.store.get(i).expect("held")))
                .collect();
            s.send(&Frame::Objects { person, objects })
                .await
                .expect("send");
        }
    });

    let dir = tempfile::tempdir().expect("dir");
    let me = Me {
        name: "cand.local",
        signer: &cand_key,
    };
    let mut link = Session::dial(ws_cand, &me, "home.local", &home_pub, [1; 32])
        .await
        .expect("dial");
    let store = FileStore::new(dir.path(), "ab12");
    let mut cand = Hive {
        key: PersonKey::from_master(&master),
        cipher: Aes256Gcm,
        store,
        me: 2,
    };
    let mut walk = Walk::new(root, Scope::Path(vec!["plan.md".into()]));
    loop {
        let ids = walk.wants(&cand).expect("walk");
        if ids.is_empty() {
            break;
        }
        link.send(&Frame::Want {
            person: "ab12".into(),
            ids,
        })
        .await
        .expect("want");
        let Frame::Objects { objects, .. } = link.recv().await.expect("objects") else {
            panic!("not objects")
        };
        for (id, sealed) in objects {
            walk.receive(&mut cand, id, sealed).expect("checks out");
        }
    }
    let entry = cand
        .lookup(&root, &["plan.md"])
        .expect("lookup")
        .expect("there");
    assert_eq!(cand.read_file(&entry.id).expect("read"), body);
    drop(link);
    server.await.expect("server");
    cand.store.drop_all().expect("drop");
    assert!(!dir.path().join("ab12").exists());
}

#[tokio::test]
async fn an_unpaired_box_cannot_open_a_link() {
    let (home_key, stranger) = (
        Signer::generate().expect("a"),
        Signer::generate().expect("s"),
    );
    let home_pub = home_key.public();
    let (ws_s, ws_home) = Pipe::pair().await;
    let server = tokio::spawn(async move {
        let me = Me {
            name: "home.local",
            signer: &home_key,
        };
        Session::answer(ws_home, &me, |_| None, [2; 32])
            .await
            .is_err()
    });
    let me = Me {
        name: "stranger.local",
        signer: &stranger,
    };
    let dialled = Session::dial(ws_s, &me, "home.local", &home_pub, [1; 32]).await;
    assert!(dialled.is_err());
    assert!(server.await.expect("server"));
}
