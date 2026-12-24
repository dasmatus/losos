//! Undo and redo, as whole canvases that share what an edit left alone.
//! The history keeps to a number of steps and to an amount of memory: a
//! file can carry one card of several megabytes, and each move of that
//! card is a copy of it.

use crate::model::Canvas;
use crate::style::Limit;
use alloc::vec::Vec;

/// One canvas to go back to, and the memory it alone holds.
#[derive(Clone, Debug)]
struct Step {
    canvas: Canvas,
    bytes: usize,
}

/// The steps of one drag share a gesture number and make one step.
#[derive(Clone, Debug, Default)]
pub(crate) struct History {
    undo: Vec<Step>,
    redo: Vec<Canvas>,
    gesture: Option<u64>,
}

impl History {
    pub(crate) fn clear(&mut self) {
        *self = History::default();
    }
    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Keeps `before` as the step to go back to.
    pub(crate) fn keep(&mut self, before: &Canvas, gesture: Option<u64>) {
        if gesture.is_some() && gesture == self.gesture {
            return;
        }
        self.gesture = gesture;
        self.push(before.clone());
        self.trim();
        self.redo.clear();
    }

    /// Adds a step, and weighs the one under it now that what changed
    /// between the two is known.
    fn push(&mut self, canvas: Canvas) {
        if let Some(last) = self.undo.last_mut() {
            last.bytes = last.canvas.bytes_beside(&canvas);
        }
        self.undo.push(Step { canvas, bytes: 0 });
    }

    /// Drops the oldest steps over the limits, never the newest one.
    fn trim(&mut self) {
        let mut bytes: usize = self.undo.iter().map(|step| step.bytes).sum();
        let mut extra = 0;
        for step in &self.undo {
            let steps = self.undo.len() - extra;
            let fits = steps <= Limit::UndoSteps.get() && bytes <= Limit::UndoBytes.get();
            if fits || steps == 1 {
                break;
            }
            bytes -= step.bytes;
            extra += 1;
        }
        self.undo.drain(..extra);
    }

    /// Forgets the last step kept, for a change refused after it.
    pub(crate) fn forget(&mut self) -> Option<Canvas> {
        self.gesture = None;
        self.undo.pop().map(|step| step.canvas)
    }

    pub(crate) fn back(&mut self, now: &Canvas) -> Option<Canvas> {
        let prev = self.undo.pop()?;
        self.redo.push(now.clone());
        self.gesture = None;
        Some(prev.canvas)
    }

    pub(crate) fn forward(&mut self, now: &Canvas) -> Option<Canvas> {
        let next = self.redo.pop()?;
        self.push(now.clone());
        self.gesture = None;
        Some(next)
    }
}

#[cfg(test)]
mod tests;
