//! One open link to a paired box: the handshake, then sealed frames both
//! ways. Generic over the stream, so tests run it over an in-memory pipe,
//! and safe over any transport: nothing after the hello is readable or
//! changeable without the two boxes' keys.

use futures_util::{SinkExt, StreamExt};
use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::{HybridSignature, KemCiphertext, KemSecret, SignPublic, Signer};
use losos_hivemind::Error;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use crate::channel::Channel;
use crate::frames::Frame;
use crate::handshake::Transcript;
use crate::hello::Hello;

/// A link whose other end proved it holds `peer`'s pinned key.
pub struct Session<S> {
    ws: WebSocketStream<S>,
    channel: Channel,
    pub peer: String,
}

/// This box: its name and its key.
pub struct Me<'a> {
    pub name: &'a str,
    pub signer: &'a Signer,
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
        let hello = Hello {
            from: me.name.into(),
            to: peer.into(),
            nonce,
            kem: kem.public()?,
        };
        Self::put(&mut ws, hello.encode()).await?;
        let welcome = Self::take(&mut ws).await?;
        let mut r = Reader(&welcome);
        let answer_nonce = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let ecdh = r.bytes()?.to_vec();
        let mlkem = r.bytes()?.to_vec();
        let sig = Self::read_sig(&mut r)?;
        let t = Transcript {
            hello,
            answer_nonce,
            ciphertext: KemCiphertext { ecdh, mlkem },
        };
        t.check_welcome(pinned, &sig)?;
        let secret = kem.decapsulate(&t.ciphertext)?;
        Self::put(&mut ws, Self::sig_bytes(&t.auth(me.signer)?)).await?;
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
        let peer_key = pinned(&hello.from).ok_or(Error::WrongId)?;
        if hello.to != me.name {
            return Err(Error::WrongId);
        }
        let (ciphertext, secret) = hello.kem.encapsulate()?;
        let t = Transcript {
            hello,
            answer_nonce: nonce,
            ciphertext,
        };
        let mut w = Writer::default();
        w.0.extend_from_slice(&nonce);
        w.bytes(&t.ciphertext.ecdh);
        w.bytes(&t.ciphertext.mlkem);
        w.0.extend_from_slice(&Self::sig_bytes(&t.welcome(me.signer)?));
        Self::put(&mut ws, w.0).await?;
        let auth = Self::take(&mut ws).await?;
        t.check_auth(&peer_key, &Self::read_sig(&mut Reader(&auth))?)?;
        Ok(Self {
            ws,
            channel: Channel::new(&secret, &t.digest(), false)?,
            peer: t.hello.from,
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

    fn sig_bytes(sig: &HybridSignature) -> Vec<u8> {
        let mut w = Writer::default();
        w.bytes(&sig.ecdsa);
        w.bytes(&sig.mldsa);
        w.0
    }

    fn read_sig(r: &mut Reader<'_>) -> Result<HybridSignature, Error> {
        let ecdsa = r.bytes()?.to_vec();
        let mldsa = r.bytes()?.to_vec();
        r.end()?;
        Ok(HybridSignature { ecdsa, mldsa })
    }
}
