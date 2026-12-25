//! The signals T3 Code sends to the shim.

use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::mpsc::UnboundedSender;

use crate::wire::Note;

/// Those that are passed on. The others cannot be caught or mean nothing.
pub(crate) struct Signals;

impl Signals {
    /// Catch them from now on.
    ///
    /// # Errors
    /// The kernel refuses.
    pub(crate) fn catch(notes: &UnboundedSender<Note>) -> std::io::Result<()> {
        for kind in [
            SignalKind::hangup(),
            SignalKind::interrupt(),
            SignalKind::quit(),
            SignalKind::terminate(),
            SignalKind::user_defined1(),
            SignalKind::user_defined2(),
        ] {
            let mut signal = signal(kind)?;
            let notes = notes.clone();
            tokio::spawn(async move {
                while signal.recv().await.is_some() {
                    let _ = notes.send(Note::Signal(kind.as_raw_value()));
                }
            });
        }
        Ok(())
    }
}
