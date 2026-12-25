//! One open link to a paired box: the handshake, then sealed frames both
//! ways. Generic over the stream, so tests run it over an in-memory pipe,
//! and safe over any transport: nothing after the hello is readable or
//! changeable without the two boxes' keys.

use futures_util::{SinkExt, StreamExt};
use losos_hivemind::hybrid::{KemSecret, SignPublic, Signer};
use losos_hivemind::Error;
use losos_hivemind_server_core::signature::SignatureBytes;
use losos_hivemind_server_core::welcome::Welcome;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use crate::channel::Channel;
use crate::frames::Frame;
use crate::handshake::Transcript;
use crate::hello::Hello;

/// A link whose other end proved it holds `peer`'s pinned key.
#[derive(losos_fields::Fields)]
#[fields(get(peer))]
pub struct Session<S> {
    ws: WebSocketStream<S>,
    channel: Channel,
    peer: String,
}

/// This box: its name and its key.
#[derive(losos_fields::Fields)]
#[fields(get(name), with(name), new)]
pub struct Me<'a> {
    name: &'a str,
    signer: &'a Signer,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Session<S> {
    /// 32 fresh random bytes: each side's nonce, never chosen by a caller.
    fn fresh_nonce() -> Result<[u8; 32], Error> {
        let rng = aws_lc_rs::rand::SystemRandom::new();
        let bytes = aws_lc_rs::rand::generate(&rng).map_err(|_| Error::Unsealed)?;
        Ok(bytes.expose())
    }

    /// Open a link to `peer`, whose key `pinned` was learned by pairing.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the answer is not signed by `pinned`;
    /// [`Error::Malformed`] when the link closes or speaks something else;
    /// [`Error::Unsealed`] when the KEM fails.
    pub async fn dial(
        mut ws: WebSocketStream<S>,
        me: &Me<'_>,
        peer: &str,
        pinned: &SignPublic,
    ) -> Result<Self, Error> {
        let nonce = Self::fresh_nonce()?;
        let kem = KemSecret::generate()?;
        let hello = Hello::build()
            .from(me.name.into())
            .to(peer.into())
            .nonce(nonce)
            .kem(kem.public()?)
            .done();
        Self::put(&mut ws, hello.encode()).await?;
        let welcome = Self::take(&mut ws).await?;
        let (answer_nonce, ciphertext, signature) = Welcome::decode(&welcome)?.into_parts();
        let t = Transcript::build()
            .hello(hello)
            .answer_nonce(answer_nonce)
            .ciphertext(ciphertext)
            .done();
        t.check_welcome(pinned, &signature)?;
        let secret = kem.decapsulate(t.ciphertext())?;
        Self::put(&mut ws, SignatureBytes::encode(&t.auth(me.signer)?)).await?;
        Ok(Self {
            ws,
            channel: Channel::new(&secret, &t.digest(), true)?,
            peer: peer.into(),
        })
    }

    /// Answer a link; `pinned` gives the key paired for a box name.
    ///
    /// # Errors
    /// [`Error::WrongId`] for an unpaired box, another name, or a bad
    /// signature; [`Error::Malformed`] as for [`Session::dial`].
    pub async fn answer(
        mut ws: WebSocketStream<S>,
        me: &Me<'_>,
        pinned: impl Fn(&str) -> Option<SignPublic>,
    ) -> Result<Self, Error> {
        let nonce = Self::fresh_nonce()?;
        let hello = Hello::decode(&Self::take(&mut ws).await?)?;
        let peer_key = pinned(hello.from()).ok_or(Error::WrongId)?;
        if *hello.to() != me.name {
            return Err(Error::WrongId);
        }
        let (ciphertext, secret) = hello.kem().encapsulate()?;
        let t = Transcript::build()
            .hello(hello)
            .answer_nonce(nonce)
            .ciphertext(ciphertext)
            .done();
        let welcome = Welcome::build()
            .nonce(nonce)
            .ciphertext(t.ciphertext().clone())
            .signature(t.welcome(me.signer)?)
            .done();
        Self::put(&mut ws, welcome.encode()).await?;
        let auth = Self::take(&mut ws).await?;
        t.check_auth(&peer_key, &SignatureBytes::decode(&auth)?)?;
        Ok(Self {
            ws,
            channel: Channel::new(&secret, &t.digest(), false)?,
            peer: t.hello().from().clone(),
        })
    }

    /// # Errors
    /// [`Error::Malformed`] when the link is closed.
    pub async fn send(&mut self, frame: &Frame) -> Result<(), Error> {
        let sealed = self.channel.seal(&frame.encode())?;
        Self::put(&mut self.ws, sealed).await
    }

    /// The next frame's bytes, whatever they are.
    pub(crate) async fn recv_bytes(&mut self) -> Result<Vec<u8>, Error> {
        let sealed = Self::take(&mut self.ws).await?;
        self.channel.open(&sealed).map_err(|_| Error::Malformed)
    }

    pub(crate) async fn send_bytes(&mut self, plain: &[u8]) -> Result<(), Error> {
        let sealed = self.channel.seal(plain)?;
        Self::put(&mut self.ws, sealed).await
    }

    /// The next frame.
    ///
    /// # Errors
    /// [`Error::Malformed`] when the link closes or sends a bad frame.
    pub async fn recv(&mut self) -> Result<Frame, Error> {
        Frame::decode(&self.recv_bytes().await?)
    }

    pub(crate) async fn put(ws: &mut WebSocketStream<S>, bytes: Vec<u8>) -> Result<(), Error> {
        ws.send(Message::Binary(bytes.into()))
            .await
            .map_err(|_| Error::Malformed)
    }

    pub(crate) async fn take(ws: &mut WebSocketStream<S>) -> Result<Vec<u8>, Error> {
        loop {
            match ws.next().await {
                Some(Ok(Message::Binary(b))) => return Ok(b.to_vec()),
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => return Err(Error::Malformed),
            }
        }
    }
}
