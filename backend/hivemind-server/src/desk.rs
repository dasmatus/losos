//! The control socket's loop: read one line from lososd, do it, write
//! one line back. Errors name the kind, never a key or a path.

use std::sync::Arc;

use losos_hivemind::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

use crate::control::Command;
use crate::hex::Hex;
use crate::pair_link::{Card, Pairing};
use crate::pairing::Code;
use crate::service::Service;

impl Service {
    /// Answer lososd on `listener` until the process ends.
    pub async fn desk(self: Arc<Self>, listener: UnixListener) {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let me = self.clone();
                    tokio::spawn(async move { me.one_request(stream).await });
                }
                Err(e) => eprintln!("<4>hivemind: control accept failed: {e}"),
            }
        }
    }

    async fn one_request(&self, stream: UnixStream) {
        let (read, mut write) = stream.into_split();
        let mut line = String::new();
        if BufReader::new(read).read_line(&mut line).await.is_err() {
            return;
        }
        let reply = match Command::parse(&line) {
            Ok(command) => match self.run_command(command).await {
                Ok(words) => format!("ok{}{words}\n", if words.is_empty() { "" } else { "\t" }),
                Err(e) => format!("error\t{e}\n"),
            },
            Err(reason) => format!("error\t{reason}\n"),
        };
        let _ = write.write_all(reply.as_bytes()).await;
    }

    async fn run_command(&self, command: Command) -> Result<String, Error> {
        match command {
            Command::PairShow => Ok(self.pairing().show().await?.into_value()),
            Command::PairType { url, code } => self.pair_typed(&url, &Code::new(code)).await,
            Command::Write { session, body } => {
                Ok(Hex::encode(&self.write(&session, &body).await?))
            }
            Command::Read { session } => Ok(Hex::encode(&self.read(&session).await?)),
            Command::Push { person, to } => self.push(&person, &to).await.map(|()| String::new()),
            Command::SignedIn { person, at } => Ok(self.signed_in(&person, &at).await?.join(",")),
            Command::End { person } => self.end(&person).await.map(|()| String::new()),
            Command::Share { session } => Ok(Hex::encode(&self.gather(&session).await?)),
            Command::List { session } => Ok(self.list(&session).await?.join(",")),
            Command::Say { topic, body } => self.words().say(topic, body).map(|()| String::new()),
            Command::Hear { topic } => self.hear(&topic).await,
            Command::Peers => self.roster().await,
            Command::Card => Ok(self.pool_card()),
            Command::Pool { gateway, boxes } => self.list_pool(&gateway, &boxes).await,
            Command::Pooled => self.pooled_boxes().await,
        }
    }

    async fn pair_typed(&self, url: &str, code: &Code) -> Result<String, Error> {
        let (ws, _) = tokio_tungstenite::connect_async(format!("{url}/pair"))
            .await
            .map_err(|_| Error::Malformed)?;
        let public = self.signer().public();
        let card = Card::build()
            .name(self.name())
            .url(self.url())
            .public(&public)
            .done();
        let peer = Pairing::typed(ws, &card, code).await?;
        self.index().pair(&peer).await.map_err(|_| Error::Storage)?;
        Ok(peer.into_name())
    }

    /// The person's session on this candidate ended: drop their copy.
    async fn end(&self, person: &str) -> Result<(), Error> {
        let here = self
            .index()
            .person(person)
            .await
            .map_err(|_| Error::Storage)?;
        if !matches!(here, Some((crate::index::Role::Candidate, _))) {
            return Err(Error::Missing);
        }
        crate::files::FileStore::new(self.objects(), person)
            .drop_all()
            .map_err(|_| Error::Storage)?;
        self.index()
            .forget(person)
            .await
            .map_err(|_| Error::Storage)
    }
}
