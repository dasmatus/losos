//! Copies of volumes (`losos-volumes`) over hivemind's links: this box
//! answers paired and pooled boxes about the copies it holds (`/volume`), and passes
//! its own volume service's requests, which come on a Unix socket, to the
//! box each one names.

use std::sync::Arc;
use std::time::Duration;

use losos_hivemind::Error;
use losos_volumes::message::{Message, Reply, Request};
use losos_volumes::relay::Framed;
use losos_volumes::scope::{Copies, Guest};
use losos_volumes::shelf::Shelf;
use losos_volumes::state::About;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{UnixListener, UnixStream};
use tokio_tungstenite::WebSocketStream;

use crate::pool::Path;
use crate::remote::Dialled;
use crate::service::Service;

/// How long a link may stay quiet or an answer take.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Wait {
    Answer = 5,
    Quiet = 120,
    /// Before copies that found no space for a new file are tried again.
    Space = 600,
}

impl Wait {
    async fn within<Out, Fail>(
        self,
        work: impl std::future::Future<Output = Result<Out, Fail>>,
    ) -> Option<Out> {
        let wait = Duration::from_secs(self as u64);
        tokio::time::timeout(wait, work).await.ok()?.ok()
    }
}

impl Service {
    /// Move the copies an older build made to new files. Each is out of
    /// reach until it is done.
    pub async fn move_volumes(shelf: Arc<Shelf>) {
        loop {
            let work = shelf.clone();
            let told = tokio::task::spawn_blocking(move || work.move_old()).await;
            let told = match told.map_err(anyhow::Error::from).flatten() {
                Ok(told) => told,
                Err(error) => return eprintln!("<3>hivemind: no volume was looked at: {error:#}"),
            };
            for name in told.moved() {
                eprintln!("<6>hivemind: volume {name}: its copy moved to a new file");
            }
            for (name, error) in told.left() {
                eprintln!("<3>hivemind: volume {name}: its copy cannot be moved yet: {error:#}");
            }
            if told.left().is_empty() {
                return;
            }
            tokio::time::sleep(Duration::from_secs(Wait::Space as u64)).await;
        }
    }

    /// Answer a paired box about this box's copies until it goes quiet.
    pub(crate) async fn answer_volumes<S>(&self, ws: WebSocketStream<S>)
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let Some(mut session) = self.greet(ws, Path::Volume).await else {
            return;
        };
        while let Some(asked) = Wait::Quiet.within(session.recv_bytes()).await {
            let Ok(guest) = self.guest(session.peer()).await else {
                return;
            };
            let Ok(answer) = self.volume_answer(Some(guest), &asked).await else {
                return;
            };
            if session.send_bytes(&answer).await.is_err() {
                return;
            }
        }
    }

    /// The answer to one encoded request, from this box without a `guest`.
    async fn volume_answer(&self, guest: Option<Guest>, asked: &[u8]) -> anyhow::Result<Vec<u8>> {
        let asked = Message::<Request>::decode(asked)?;
        if *asked.head() == Request::About {
            let about = self.about().await?;
            return Message::from(Reply::About(about)).encode();
        }
        let Some(copies) = self.shelf().clone() else {
            let none = match asked.head() {
                Request::Find { .. } => Reply::Found { state: None },
                Request::List => Reply::Volumes { records: vec![] },
                _ => Reply::Refused {
                    why: "this box keeps no volumes".to_string(),
                },
            };
            return Message::from(none).encode();
        };
        let me = self.name().clone();
        let answer = move || match guest {
            Some(guest) => copies.answer_guest(&guest, asked),
            None => copies.answer(&me, asked),
        };
        tokio::task::spawn_blocking(move || answer().encode()).await?
    }

    async fn about(&self) -> anyhow::Result<About> {
        let peers = self.index().peers().await;
        let peers = peers.map_err(|_| anyhow::anyhow!("the index does not answer"))?;
        let pool = self.reached(Path::Volume).await;
        let pool = pool.map_err(|_| anyhow::anyhow!("the index does not answer"))?;
        let copies = self.shelf().as_deref();
        Ok(About::build()
            .name(self.name().clone())
            .peers(
                peers
                    .into_iter()
                    .map(super::peers::Peer::into_name)
                    .collect(),
            )
            .shares((self.standby() || self.pooled()) && copies.is_some())
            .free(copies.map_or(0, Copies::spare))
            .used(copies.map_or(0, Shelf::used))
            .apart(true)
            .pool(
                pool.into_iter()
                    .map(super::peers::Peer::into_name)
                    .collect(),
            )
            .done())
    }

    /// Answer the volume service on `listener` until the process ends.
    pub async fn volume_desk(self: Arc<Self>, listener: UnixListener) {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let me = self.clone();
                    tokio::spawn(async move { Box::pin(me.pass_on(stream)).await });
                }
                Err(error) => eprintln!("<4>hivemind: volume accept failed: {error}"),
            }
        }
    }

    /// Pass each request on one connection to the box its first frame names.
    async fn pass_on(&self, mut stream: UnixStream) -> Option<()> {
        let to = String::from_utf8(Framed::take(&mut stream).await.ok()?).ok()?;
        let mut link: Option<Dialled> = None;
        loop {
            let asked = Framed::take(&mut stream).await.ok()?;
            let answer = if to.is_empty() {
                self.volume_answer(None, &asked).await
            } else {
                Box::pin(self.ask_volumes(&mut link, &to, &asked))
                    .await
                    .ok_or_else(|| anyhow::anyhow!("{to} is out of reach"))
            };
            let answer = Framed::answer(answer);
            Framed::put(&mut stream, &answer).await.ok()?;
        }
    }

    /// Ask `to` over `link`. One that broke while quiet is dialled again;
    /// every request is safe to ask twice.
    async fn ask_volumes(
        &self,
        link: &mut Option<Dialled>,
        to: &str,
        asked: &[u8],
    ) -> Option<Vec<u8>> {
        if let Some(mut open) = link.take() {
            if let Some(answer) = Wait::Answer.within(Self::exchange(&mut open, asked)).await {
                *link = Some(open);
                return Some(answer);
            }
        }
        let mut open = Box::pin(Wait::Answer.within(self.dial_at(to, Path::Volume))).await?;
        let answer = Wait::Answer
            .within(Self::exchange(&mut open, asked))
            .await?;
        *link = Some(open);
        Some(answer)
    }

    async fn exchange(link: &mut Dialled, asked: &[u8]) -> Result<Vec<u8>, Error> {
        link.send_bytes(asked).await?;
        link.recv_bytes().await
    }
}
