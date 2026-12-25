//! What a frame does when it comes in.

use losos_t3_core::Frame;

use super::Engine;
use crate::files::Todo;

/// What a barrier is for, by its number. Folders being opened use the rest.
#[repr(u32)]
pub(super) enum Purpose {
    Beat = 0,
    Again = 1,
}

impl Engine {
    /// Whether a frame may rest on files that came before it.
    pub(super) fn waits(frame: &Frame) -> bool {
        !matches!(
            frame,
            Frame::Put(_)
                | Frame::PutMore(_)
                | Frame::Gone(_)
                | Frame::Want(_)
                | Frame::Barrier(_)
                | Frame::BarrierDone(_)
                | Frame::Signal(_)
        )
    }

    /// Do what a frame says, or give it back when that is not decided here.
    pub(super) fn take(&mut self, frame: Frame) -> anyhow::Result<Option<Frame>> {
        let todo = match frame {
            Frame::Put(put) => self.sync.put(put)?,
            Frame::PutMore(piece) => self.sync.piece(piece)?,
            Frame::Gone(gone) => self.sync.gone(&gone)?,
            Frame::Want(path) => {
                self.outbox.asked(path.bytes().len())?;
                self.outbox.push_path(path, true);
                Todo::Nothing
            }
            Frame::Barrier(number) => {
                self.outbox.asked(0)?;
                self.send(Frame::BarrierDone(number));
                if number > Purpose::Again as u32 {
                    return Ok(Some(frame));
                }
                Todo::Nothing
            }
            Frame::BarrierDone(number) if number == Purpose::Beat as u32 => Todo::Nothing,
            Frame::BarrierDone(number) if number == Purpose::Again as u32 => {
                self.again = self.again.saturating_sub(1);
                Todo::Nothing
            }
            Frame::Bytes(stream, bytes) => {
                self.streams.write(stream, bytes);
                Todo::Nothing
            }
            // The second end of a stream is news: nobody reads it there.
            Frame::End(stream) if !self.streams.end(stream) => Todo::Nothing,
            frame => return Ok(Some(frame)),
        };
        match todo {
            Todo::Nothing => {}
            Todo::Send(path) => {
                self.outbox.asked(path.bytes().len())?;
                self.send_path(path);
            }
            Todo::Again(path) => {
                self.outbox.asked(path.bytes().len())?;
                self.again += 1;
                self.send_first(Frame::Want(path));
                self.send_first(Frame::Barrier(Purpose::Again as u32));
            }
        }
        Ok(None)
    }
}
