//! One open link to a paired box: the handshake, then frames both ways.
//! Generic over the stream, so tests run it over an in-memory pipe.

use futures_util::{SinkExt, StreamExt};
use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::hybrid::{HybridSignature, SignPublic, Signer};
use losos_hivemind::Error;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;

use crate::frames::Frame;
use crate::handshake::{Hello, Transcript};

/// A link whose other end proved it holds `peer`'s pinned key.
pub struct Session<S> {
    ws: WebSocketStream<S>,
    pub peer: String,
}

/// This box: its name and its key.
pub struct Me<'a> {
    pub name: &'a str,
    pub signer: &'a Signer,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Session<S> {
    /// Open a link to `peer`, whose key `pinned` was learned by pairing.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the answer is not signed by `pinned`;
    /// [`Error::Malformed`] when the link closes or speaks something else.
    pub async fn dial(
        mut ws: WebSocketStream<S>,
        me: &Me<'_>,
        peer: &str,
        pinned: &SignPublic,
        nonce: [u8; 32],
    ) -> Result<Self, Error> {
        let hello = Hello {
            from: me.name.into(),
            to: peer.into(),
            nonce,
        };
        Self::put(&mut ws, hello.encode()).await?;
        let welcome = Self::take(&mut ws).await?;
        let mut r = Reader(&welcome);
        let answer_nonce = r.take(32)?.try_into().map_err(|_| Error::Malformed)?;
        let sig = Self::read_sig(&mut r)?;
        let t = Transcript {
            hello,
            answer_nonce,
        };
        t.check_welcome(pinned, &sig)?;
        Self::put(&mut ws, Self::sig_bytes(&t.auth(me.signer)?)).await?;
        Ok(Self {
            ws,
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
        nonce: [u8; 32],
    ) -> Result<Self, Error> {
        let hello = Hello::decode(&Self::take(&mut ws).await?)?;
        let peer_key = pinned(&hello.from).ok_or(Error::WrongId)?;
        if hello.to != me.name {
            return Err(Error::WrongId);
        }
        let t = Transcript {
            hello,
            answer_nonce: nonce,
        };
        let mut w = Writer::default();
        w.0.extend_from_slice(&nonce);
        w.0.extend_from_slice(&Self::sig_bytes(&t.welcome(me.signer)?));
        Self::put(&mut ws, w.0).await?;
        let auth = Self::take(&mut ws).await?;
        t.check_auth(&peer_key, &Self::read_sig(&mut Reader(&auth))?)?;
        Ok(Self {
            ws,
            peer: t.hello.from,
        })
    }

    /// # Errors
    /// [`Error::Malformed`] when the link is closed.
    pub async fn send(&mut self, frame: &Frame) -> Result<(), Error> {
        Self::put(&mut self.ws, frame.encode()).await
    }

    /// The next frame.
    ///
    /// # Errors
    /// [`Error::Malformed`] when the link closes or sends a bad frame.
    pub async fn recv(&mut self) -> Result<Frame, Error> {
        Frame::decode(&Self::take(&mut self.ws).await?)
    }

    async fn put(ws: &mut WebSocketStream<S>, bytes: Vec<u8>) -> Result<(), Error> {
        ws.send(Message::Binary(bytes.into()))
            .await
            .map_err(|_| Error::Malformed)
    }

    async fn take(ws: &mut WebSocketStream<S>) -> Result<Vec<u8>, Error> {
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
