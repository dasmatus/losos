//! The pairing exchange on the wire. The owner asks one box to show a
//! code ([`Pairing::show`]) and types it on the other, which dials the
//! first and sends its name, its link address and its offer. The shown
//! side checks the offer against the code and answers with its own. A
//! code is taken by its first try, right or wrong, and lasts ten minutes.

use std::time::{Duration, Instant};

use losos_hivemind::Error;
use losos_hivemind_server_core::exchange::Introduction;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::Mutex;
use tokio_tungstenite::WebSocketStream;

use crate::link::Session;
use crate::pairing::Code;
use crate::peers::Peer;

pub use losos_hivemind_server_core::exchange::Card;

/// How long a shown code works.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Lifetime {
    Seconds = 600,
}

/// The code this box is showing, if any.
#[derive(Default)]
pub struct Pairing {
    shown: Mutex<Option<(Code, Instant)>>,
}

impl Pairing {
    /// Show a fresh code, replacing any earlier one.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when no random bytes can be had.
    pub async fn show(&self) -> Result<Code, Error> {
        let mut bytes = [0u8; 13];
        aws_lc_rs::rand::fill(&mut bytes).map_err(|_| Error::Unsealed)?;
        let code = Code::from_random(&bytes);
        let until = Instant::now() + Duration::from_secs(Lifetime::Seconds as u64);
        *self.shown.lock().await = Some((code.clone(), until));
        Ok(code)
    }

    /// Whether a code is showing; the pairing path is closed otherwise.
    pub async fn open(&self) -> bool {
        matches!(&*self.shown.lock().await, Some((_, until)) if Instant::now() < *until)
    }

    /// Answer the box the code was typed on; the peer to pin.
    ///
    /// # Errors
    /// [`Error::WrongId`] when no code is showing or the offer does not
    /// prove it; [`Error::Malformed`] for anything else on the wire.
    pub async fn answer<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        mut ws: WebSocketStream<S>,
        me: &Card<'_>,
    ) -> Result<Peer, Error> {
        let asked = Session::take(&mut ws).await?;
        let shown = self.shown.lock().await.take();
        let Some((code, _)) = shown.filter(|(_, until)| Instant::now() < *until) else {
            return Err(Error::WrongId);
        };
        let peer = Introduction::decode(&asked)?.accept(&code, false)?;
        Session::put(&mut ws, me.shown(&code).encode()).await?;
        Ok(peer)
    }

    /// Type `code` toward a box that shows it; the peer to pin.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the answer does not prove the code.
    pub async fn typed<S: AsyncRead + AsyncWrite + Unpin>(
        mut ws: WebSocketStream<S>,
        me: &Card<'_>,
        code: &Code,
    ) -> Result<Peer, Error> {
        Session::put(&mut ws, me.typed(code).encode()).await?;
        Introduction::decode(&Session::take(&mut ws).await?)?.accept(code, true)
    }
}
