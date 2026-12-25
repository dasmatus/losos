//! The box's one running copy of a disk image from LosOS Cloud to the edge.
//! It runs on its own thread, so closing the page does not stop it.

use super::cloud_file::CloudFile;
use super::copy_end::End;
use super::edge_pipe::EdgePipe;
use super::Answer;
use crate::market::Refused;
use serde_json::{json, Value};
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// One copy, watched by the page while its thread works.
pub(crate) struct CloudCopy {
    id: String,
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
            None if self.is_stopped() => ("stopping", None, None),
            None => ("copying", None, None),
            Some(End::Stored(id)) => ("stored", Some(id.clone()), None),
            Some(End::Failed(why)) => ("failed", None, Some(why.clone())),
        };
        json!({
            "id": self.id,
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

    /// Carry the copy through. The page reads how it ended only after
    /// [`CloudCopies::settle`].
    pub(crate) fn carry(&self, mut file: CloudFile, pipe: EdgePipe) -> End {
        End::of(match self.send(&mut file, pipe) {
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
        })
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
            id: crate::cloud::util::random_token(16),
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

    /// The thread is done with `copy`: show how it ended, or give the place
    /// back when it was called off. Unless the edge is to keep the image,
    /// `clean_up` comes first, and the place stays taken meanwhile.
    pub(crate) fn settle(&self, copy: &Arc<CloudCopy>, end: End, clean_up: impl FnOnce()) {
        // Under the slot's lock, so a stop comes before this or after it.
        let slot = self.slot();
        if matches!(end, End::Stored(_)) && !copy.is_stopped() {
            *copy.end() = Some(end);
            return;
        }
        drop(slot);
        clean_up();
        let mut slot = self.slot();
        if copy.is_stopped() {
            *slot = None;
        } else {
            *copy.end() = Some(end);
        }
    }

    /// Call the copy `id` off, or dismiss it once it ended. A copy called
    /// off keeps the place until its thread has cleaned up. Any other copy
    /// is left alone: the page that asked was looking at an older one. The
    /// answer still shows a copy just dismissed, so a stop that came too
    /// late can be told from one that worked.
    pub(crate) fn stop(&self, id: &str) -> Value {
        let mut slot = self.slot();
        if let Some(copy) = slot.as_ref().filter(|copy| copy.id == id) {
            if copy.is_running() {
                copy.stopped.store(true, Ordering::Relaxed);
            } else {
                return json!({ "copy": slot.take().map(|ended| ended.view()) });
            }
        }
        json!({ "copy": slot.as_ref().map(|copy| copy.view()) })
    }

    /// Call off whatever is running: the box is leaving the market.
    pub(crate) fn call_off(&self) {
        if let Some(copy) = self.slot().as_ref().filter(|copy| copy.is_running()) {
            copy.stopped.store(true, Ordering::Relaxed);
        }
    }

    /// `{"copy": null}`, or the copy the page shows.
    pub(crate) fn view(&self) -> Value {
        json!({ "copy": self.slot().as_ref().map(|copy| copy.view()) })
    }
}
