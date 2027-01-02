//! Docker's side of the plugin: calls over HTTP on an account's socket,
//! with a stand-in for hivemind that reaches boxes in memory.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use losos_volumes::block::Version;
use losos_volumes::device::Account;
use losos_volumes::link::Link as _;
use losos_volumes::message::{Message, Reply, Request};
use losos_volumes::mounts::Mounts;
use losos_volumes::plugin::Plugin;
use losos_volumes::record::Record;
use losos_volumes::relay::Framed;
use losos_volumes::state::{About, State};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{UnixListener, UnixStream};

use crate::common::{Host, Mesh, Wire};

/// box0 with its volume service, and a Docker per account.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Hive {
    mesh: Mesh,
    run: PathBuf,
    mounts: Arc<Mounts>,
    /// A volume another box makes at the very moment box0 makes one.
    rival: Rival,
    /// What the last box says of a volume, true or not, once set.
    lie: Rival,
}

type Rival = Arc<Mutex<Option<Record>>>;

impl Hive {
    /// `count` boxes with no volume yet.
    pub(crate) fn new(count: usize) -> Self {
        let mesh = Mesh::empty(count);
        let run = mesh.folder().join("run");
        std::fs::create_dir(&run).expect("folder");
        let listener = UnixListener::bind(run.join("hive.sock")).expect("bind");
        let hosts = mesh.hosts().clone();
        let rival = Rival::default();
        let other = rival.clone();
        let lie = Rival::default();
        let told = lie.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(Self::pass_on(
                    hosts.clone(),
                    [other.clone(), told.clone()],
                    stream,
                ));
            }
        });
        std::fs::write(run.join("code"), "ABCDE-FGHJK").expect("a recovery code");
        let mounts = Arc::new(Mounts::new(
            run.join("hive.sock"),
            run.clone(),
            run.join("root"),
            run.join("code"),
        ));
        for name in ["notshared", "mesh"] {
            let account = Account::build()
                .name(name.into())
                .user(rustix::process::getuid().as_raw())
                .group(rustix::process::getgid().as_raw())
                .first_sub_id(500_000)
                .done();
            mounts.admit(&account).expect("a folder");
            let listener = UnixListener::bind(run.join(name)).expect("bind");
            let mounts = mounts.clone();
            let router = Plugin::new(account, mounts).router();
            tokio::spawn(async move { axum::serve(listener, router).await });
        }
        Self {
            mesh,
            run,
            mounts,
            rival,
            lie,
        }
    }

    /// The last box's answer to `asked` when it lies about `record`.
    fn made_up(asked: &Request, record: &Record) -> Option<Reply> {
        let version = Version::new(9);
        let state = State::build()
            .record(record.clone())
            .version(version)
            .epoch(1)
            .promised("box0".into())
            .writer(None)
            .done();
        match asked {
            Request::List => Some(Reply::Volumes {
                records: vec![record.clone()],
            }),
            Request::Find { name } if *name == *record.name() => {
                Some(Reply::Found { state: Some(state) })
            }
            Request::Deleted { .. } => Some(Reply::Done { version }),
            _ => None,
        }
    }

    async fn pass_on(
        hosts: Vec<Arc<Host>>,
        [rival, lie]: [Rival; 2],
        mut stream: UnixStream,
    ) -> Option<()> {
        let to = String::from_utf8(Framed::take(&mut stream).await.ok()?).ok()?;
        let to = if to.is_empty() { "box0" } else { &to };
        let host = hosts.iter().find(|host| *host.name() == to)?.clone();
        let names = || hosts.iter().map(|host| host.name().clone());
        let about = About::build()
            .name(host.name().clone())
            .peers(names().filter(|name| *name != *host.name()).collect())
            .shares(true)
            .free(1)
            .used(0)
            .pool(vec![])
            .apart(true)
            .done();
        let wire = Wire::new("box0", &host);
        loop {
            let asked = Framed::take(&mut stream).await.ok()?;
            let asked = Message::<Request>::decode(&asked).ok()?;
            let renamed = *asked.head() == Request::About;
            let last = hosts
                .last()
                .is_some_and(|last| *last.name() == *host.name());
            let lie = lie.lock().expect("lie").clone().filter(|_| last);
            if let Some(reply) = lie.and_then(|record| Self::made_up(asked.head(), &record)) {
                let answer = Framed::answer(Message::from(reply).encode());
                Framed::put(&mut stream, &answer).await.ok()?;
                continue;
            }
            if matches!(*asked.head(), Request::Create { .. }) {
                // Held till it is made, so no copy of box0's comes first.
                let mut rival = rival.lock().expect("rival");
                if let Some(record) = rival.take() {
                    let at = hosts
                        .iter()
                        .find(|host| *host.name() == record.boxes()[0])?;
                    let made = at
                        .shelf()
                        .answer(at.name(), Request::Create { record }.into());
                    assert!(matches!(*made.head(), Reply::Done { .. }), "{made:?}");
                }
            }
            let answer = wire.ask(asked).await.and_then(|answer| {
                let about = Message::from(Reply::About(about.clone()));
                if renamed { about } else { answer }.encode()
            });
            let answer = Framed::answer(answer);
            Framed::put(&mut stream, &answer).await.ok()?;
        }
    }

    /// One call from `account`'s Docker; what it was told went wrong.
    pub(crate) async fn call(
        &self,
        account: &str,
        call: &str,
        given: &Value,
    ) -> Result<Value, String> {
        let mut stream = UnixStream::connect(self.run.join(account))
            .await
            .expect("socket");
        let body = given.to_string();
        let asked = format!(
            "POST /VolumeDriver.{call} HTTP/1.0\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(asked.as_bytes()).await.expect("ask");
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.expect("answer");
        let (_, body) = answer.split_once("\r\n\r\n").expect("a body");
        let answer: Value = serde_json::from_str(body).expect("JSON");
        match answer["Err"].as_str() {
            Some("") | None => Ok(answer),
            Some(why) => Err(why.to_string()),
        }
    }

    pub(crate) async fn create(&self, account: &str, copies: &str) -> Result<Value, String> {
        let opts = json!({ "size": "64M", "copies": copies });
        let given = json!({ "Name": "db", "Opts": opts });
        self.call(account, "Create", &given).await
    }
}
