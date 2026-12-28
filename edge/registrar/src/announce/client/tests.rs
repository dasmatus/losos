use super::{Announcer, Beat};
use crate::opts::{AnnounceOpts, Mode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A box whose registrar has the old routes alone and answers every
/// heartbeat with `body`.
struct Bench {
    dir: std::path::PathBuf,
    url: String,
}

impl Bench {
    async fn answering(body: String) -> Self {
        let name = crate::identity::random_hex(8).unwrap();
        let dir = std::env::temp_dir().join(format!("losos-announce-{name}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("token"), "t0ken").unwrap();
        std::fs::write(dir.join("names"), "kept.example.test\n").unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut request = [0u8; 4096];
                let _ = socket.read(&mut request).await;
                if request.starts_with(b"POST /graphql ") {
                    let none = b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n";
                    let _ = socket.write_all(none).await;
                    continue;
                }
                let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", body.len());
                let _ = socket.write_all(head.as_bytes()).await;
                let _ = socket.write_all(body.as_bytes()).await;
            }
        });
        Self { dir, url }
    }

    fn opts(&self, url: &str) -> AnnounceOpts {
        let file = |name: &str| self.dir.join(name).to_string_lossy().into_owned();
        let args = ["announce", "--registrar-url", url, "--appliance-id", "box"]
            .into_iter()
            .chain(["--hostname", "box.example.test", "--token-file"])
            .map(str::to_string)
            .chain([file("token"), "--tls-names-file".into(), file("names")]);
        match crate::opts::parse(args.collect()).unwrap() {
            Mode::Announce(opts) => opts,
            _ => unreachable!(),
        }
    }

    fn names(&self) -> String {
        std::fs::read_to_string(self.dir.join("names")).unwrap()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[tokio::test]
async fn an_oversized_heartbeat_answer_fails_and_changes_nothing() {
    let bench = Bench::answering(format!("{{\"pad\":\"{}\"}}", "x".repeat(1 << 20))).await;
    let opts = bench.opts(&bench.url);
    let announcer = Announcer::new(&opts).await.unwrap();
    assert!(matches!(announcer.heartbeat(None).await, Beat::Failed));
    assert_eq!(bench.names(), "kept.example.test\n");
}

#[tokio::test]
async fn an_ordinary_heartbeat_answer_is_kept() {
    let bench = Bench::answering("{\"candidates\":[]}".into()).await;
    let opts = bench.opts(&bench.url);
    let announcer = Announcer::new(&opts).await.unwrap();
    assert!(matches!(announcer.heartbeat(None).await, Beat::Taken));
}

#[tokio::test]
async fn a_cleartext_registrar_on_the_internet_is_refused_before_the_token_is_read() {
    let bench = Bench::answering(String::new()).await;
    std::fs::remove_file(bench.dir.join("token")).unwrap();
    let opts = bench.opts("http://203.0.113.9:8443");
    let why = Announcer::new(&opts).await.err().unwrap().to_string();
    assert!(why.contains("must be https://"), "{why}");
}
