//! Two real services on loopback, driven through their control sockets
//! as lososd drives them: pair with a code, write at home, hand the head
//! to a candidate, read there lazily, and drop it after a sign-in elsewhere.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::pair_link::Pairing;
use losos_hivemind_server::service::Service;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, UnixListener, UnixStream};

struct Running {
    control: PathBuf,
    url: String,
    objects: PathBuf,
}

impl Running {
    async fn start(dir: &Path, name: &str) -> Self {
        let links = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("ws://{}", links.local_addr().expect("addr"));
        let control = dir.join(format!("{name}.sock"));
        let desk = UnixListener::bind(&control).expect("control");
        let objects = dir.join(name);
        let service = Arc::new(Service {
            name: name.into(),
            url: url.clone(),
            signer: Signer::generate().expect("key"),
            index: Index::open(&dir.join(format!("{name}.db")))
                .await
                .expect("index"),
            objects: objects.clone(),
            me: Service::writer_id(name),
            pairing: Pairing::default(),
            standby: name != "home.local",
        });
        tokio::spawn(service.clone().desk(desk));
        tokio::spawn(service.run(links));
        Self {
            control,
            url,
            objects,
        }
    }

    async fn ask(&self, line: &str) -> String {
        let mut stream = UnixStream::connect(&self.control).await.expect("connect");
        stream
            .write_all(format!("{line}\n").as_bytes())
            .await
            .expect("write");
        let mut reply = String::new();
        BufReader::new(stream)
            .read_line(&mut reply)
            .await
            .expect("read");
        reply.trim_end().to_string()
    }
}

#[tokio::test]
async fn a_candidate_reads_lazily_and_drops_after_a_sign_in_elsewhere() {
    let dir = tempfile::tempdir().expect("dir");
    let home = Running::start(dir.path(), "home.local").await;
    let cand = Running::start(dir.path(), "cand.local").await;
    let third = Running::start(dir.path(), "third.local").await;

    for other in [&cand, &third] {
        let code = home.ask("pair-show").await;
        let code = code.strip_prefix("ok\t").expect("a code");
        let typed = other.ask(&format!("pair-type\t{}\t{code}", home.url)).await;
        assert_eq!(typed, "ok\thome.local");
    }
    let stale = third
        .ask(&format!("pair-type\t{}\tabcdabcdabcdabcdabcd", home.url))
        .await;
    assert!(stale.starts_with("error"), "no code is showing");

    let (person, key) = ("ab12", "07".repeat(32));
    let big = Walker::noise(1, 60_000);
    let wrote = home
        .ask(&format!("write\t{person}\t{key}\tnotes/plan.md\t{big}"))
        .await;
    assert!(wrote.starts_with("ok\t"));
    let other = home
        .ask(&format!(
            "write\t{person}\t{key}\tphotos/cat.raw\t{}",
            Walker::noise(2, 90_000)
        ))
        .await;
    assert!(other.starts_with("ok\t"));

    let pushed = home
        .ask(&format!("push\t{person}\tcand.local,third.local"))
        .await;
    assert_eq!(pushed, "ok");
    let read = cand
        .ask(&format!("read\t{person}\t{key}\tnotes/plan.md"))
        .await;
    assert_eq!(read, format!("ok\t{big}"));

    let held = Walker::bytes(&cand.objects.join(person));
    assert!(
        held > 60_000 && held < 90_000,
        "only the plan came over: {held}"
    );

    let dropped = home.ask(&format!("signed-in\t{person}\tcand.local")).await;
    assert_eq!(dropped, "ok\tthird.local");
    for _ in 0..50 {
        if !third.objects.join(person).exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert!(
        !third.objects.join(person).exists(),
        "third dropped its copy"
    );
    assert!(
        cand.objects.join(person).exists(),
        "the signed-in box keeps it"
    );
    assert_eq!(cand.ask(&format!("end\t{person}")).await, "ok");
    assert!(!cand.objects.join(person).exists());
}

struct Walker;

impl Walker {
    /// `len` bytes that do not repeat, as hex, so chunks do not dedupe.
    fn noise(seed: u64, len: usize) -> String {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x.to_le_bytes()[0]
            })
            .collect();
        losos_hivemind_server::hex::Hex::encode(&bytes)
    }

    fn bytes(dir: &Path) -> u64 {
        std::fs::read_dir(dir).map_or(0, |entries| {
            entries
                .flatten()
                .map(|e| match e.metadata() {
                    Ok(m) if m.is_dir() => Self::bytes(&e.path()),
                    Ok(m) => m.len(),
                    Err(_) => 0,
                })
                .sum()
        })
    }
}
