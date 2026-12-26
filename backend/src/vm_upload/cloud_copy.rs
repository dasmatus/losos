//! The box's one running copy of a disk image from LosOS Cloud to the edge.
//! It runs on its own thread, so closing the page does not stop it.

use super::cloud_file::CloudFile;
use super::edge_pipe::EdgePipe;
use super::Answer;
use crate::market::Refused;
use serde_json::{json, Value};
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How a copy ended.
enum End {
    /// The edge keeps the image under this id.
    Stored(String),
    /// Why it does not, in words for the page.
    Failed(String),
}

/// One copy, watched by the page while its thread works.
pub(crate) struct CloudCopy {
    name: String,
    size: u64,
    sent: AtomicU64,
    stopped: AtomicBool,
    end: Mutex<Option<End>>,
}

impl CloudCopy {
    fn end(&self) -> MutexGuard<'_, Option<End>> {
        self.end.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_running(&self) -> bool {
        self.end().is_none()
    }

    /// Whether someone called the copy off.
    pub(crate) fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }

    /// What the page reads. The file's place in LosOS Cloud is not in it:
    /// everybody who may use the market sees this.
    fn view(&self) -> Value {
        let (state, upload_id, error) = match &*self.end() {
            None => ("copying", None, None),
            Some(End::Stored(id)) => ("stored", Some(id.clone()), None),
            Some(End::Failed(why)) => ("failed", None, Some(why.clone())),
        };
        json!({
            "name": self.name,
            "size": self.size,
            "sent": self.sent.load(Ordering::Relaxed),
            "state": state,
            "upload_id": upload_id,
            "error": error,
        })
    }

    /// Send the whole of `file` into `pipe`. A file that ends early, or a
    /// copy called off, leaves `pipe` unfinished, which breaks the transfer.
    pub(super) fn send(&self, file: &mut impl Read, mut pipe: EdgePipe) -> anyhow::Result<Answer> {
        let mut chunk = vec![0; 256 * 1024];
        loop {
            if self.is_stopped() {
                anyhow::bail!("the copy was called off");
            }
            let read = file.read(&mut chunk)?;
            if read == 0 {
                break;
            }
            if pipe.send(&chunk[..read]).is_err() {
                // curl has gone: its answer says why, a refusal included.
                return pipe.finish();
            }
            self.sent.fetch_add(read as u64, Ordering::Relaxed);
        }
        let sent = self.sent.load(Ordering::Relaxed);
        if sent != self.size {
            anyhow::bail!("LosOS Cloud sent {sent} of {} bytes", self.size);
        }
        pipe.finish()
    }

    /// Carry the copy through and note how it ended. `true` once the edge
    /// keeps the image and nobody called the copy off.
    pub(crate) fn carry(&self, mut file: CloudFile, pipe: EdgePipe) -> bool {
        let stored = match self.send(&mut file, pipe) {
            Ok(answer) => answer.stored(),
            Err(error) => {
                if !self.is_stopped() {
                    tracing::error!(?error, "copying an image to the edge failed");
                }
                Err(Refused {
                    status: 502,
                    message: "the image did not reach the edge".to_string(),
                })
            }
        };
        let end = match stored {
            Ok(kept) => match kept.get("upload_id").and_then(Value::as_str) {
                Some(id) => End::Stored(id.to_string()),
                None => End::Failed("the edge did not take the image".to_string()),
            },
            Err(refused) => End::Failed(refused.message),
        };
        let kept = matches!(end, End::Stored(_)) && !self.is_stopped();
        *self.end() = Some(end);
        kept
    }
}

/// The running copy, or the last one until it is dismissed.
#[derive(Default)]
pub(crate) struct CloudCopies(Mutex<Option<Arc<CloudCopy>>>);

impl CloudCopies {
    fn slot(&self) -> MutexGuard<'_, Option<Arc<CloudCopy>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Take the box's one place for a copy, refused while another runs.
    pub(crate) fn begin(&self, name: &str, size: u64) -> Result<Arc<CloudCopy>, Refused> {
        let mut slot = self.slot();
        if slot.as_ref().is_some_and(|copy| copy.is_running()) {
            return Err(Refused {
                status: 409,
                message: "another image is being copied; wait for it or stop it".to_string(),
            });
        }
        let copy = Arc::new(CloudCopy {
            name: name.to_string(),
            size,
            sent: AtomicU64::new(0),
            stopped: AtomicBool::new(false),
            end: Mutex::new(None),
        });
        *slot = Some(Arc::clone(&copy));
        Ok(copy)
    }

    /// Give the place back: `copy` never started.
    pub(crate) fn forget(&self, copy: &Arc<CloudCopy>) {
        let mut slot = self.slot();
        if slot.as_ref().is_some_and(|held| Arc::ptr_eq(held, copy)) {
            *slot = None;
        }
    }

    /// Call the running copy off, or dismiss one that ended.
    pub(crate) fn stop(&self) {
        if let Some(copy) = self.slot().take() {
            copy.stopped.store(true, Ordering::Relaxed);
        }
    }

    /// `{"copy": null}`, or the copy the page shows.
    pub(crate) fn view(&self) -> Value {
        json!({ "copy": self.slot().as_ref().map(|copy| copy.view()) })
    }
}
