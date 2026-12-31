//! Real services on loopback, driven through their control sockets as
//! lososd drives them.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::pair_link::Pairing;
use losos_hivemind_server::service::Service;
use losos_hivemind_server::words::Words;
use losos_volumes::shelf::Shelf;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, UnixListener, UnixStream};

#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Running {
    control: PathBuf,
    url: String,
    objects: PathBuf,
}

impl Running {
    pub(crate) async fn start(dir: &Path, name: &str) -> Self {
        Self::started(dir, name).await.0
    }

    /// The box, and the service it runs.
    pub(crate) async fn started(dir: &Path, name: &str) -> (Self, Arc<Service>) {
        let links = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("ws://{}", links.local_addr().expect("addr"));
        let control = dir.join(format!("{name}.sock"));
        let desk = UnixListener::bind(&control).expect("control");
        let objects = dir.join(name);
        let copies = dir.join(format!("{name}.volumes"));
        std::fs::create_dir(&copies).expect("folder");
        let volumes = dir.join(format!("{name}.volumes.sock"));
        let volume_desk = UnixListener::bind(&volumes).expect("volume socket");
        let signer = Signer::generate().expect("key");
        let service = Arc::new(
            Service::build()
                .me(Service::writer_id(&signer.public()))
                .name(name.into())
                .url(url.clone())
                .signer(signer)
                .index(
                    Index::open(&dir.join(format!("{name}.db")))
                        .await
                        .expect("index"),
                )
                .objects(objects.clone())
                .pairing(Pairing::default())
                .standby(name != "home.local")
                .pooled(name != "home.local")
                .shelf(Some(Arc::new(
                    Shelf::new(copies, Shelf::usual_lease()).with_reserve(0),
                )))
                .words(Words::default())
                .done(),
        );
        tokio::spawn(service.clone().desk(desk));
        tokio::spawn(service.clone().volume_desk(volume_desk));
        tokio::spawn(service.clone().run(links));
        let running = Self {
            control,
            url,
            objects,
        };
        (running, service)
    }

    pub(crate) async fn ask(&self, line: &str) -> String {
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

    /// Pair `self` with `other`: `self` shows a code, `other` types it.
    pub(crate) async fn pair(&self, other: &Self) -> String {
        let code = self.ask("pair-show").await;
        let code = code.strip_prefix("ok\t").expect("a code");
        other.ask(&format!("pair-type\t{}\t{code}", self.url)).await
    }
}
