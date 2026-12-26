//! One open diagram: the canvas, its undo history, where new ids come from,
//! its name and whether it changed since it was last kept.

use crate::history::History;
use crate::model::Canvas;
use crate::style::Limit;
use alloc::{format, string::String};
use serde_json::{Map, Value};

/// Ids: sixteen hex digits, as Obsidian writes them, from a counter mixed
/// with a seed (splitmix64), skipping any already in the canvas.
#[derive(Clone, Debug)]
pub(crate) struct Ids {
    seed: u64,
    n: u64,
}

impl Ids {
    pub(crate) fn new(seed: u64) -> Ids {
        Ids { seed, n: 0 }
    }

    pub(crate) fn next(&mut self, canvas: &Canvas) -> String {
        loop {
            self.n += 1;
            let id = format!("{:016x}", self.mix());
            if !canvas.has_id(&id) {
                return id;
            }
        }
    }

    /// splitmix64 of the seed and the counter.
    fn mix(&self) -> u64 {
        let mut z = (self.seed ^ self.n).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

pub(crate) struct Diagram {
    pub canvas: Canvas,
    pub history: History,
    pub ids: Ids,
    /// The diagram's name, written into the file as `losos.name`.
    pub name: String,
    /// Changed since `take_last` last kept it.
    pub dirty: bool,
}

impl Diagram {
    pub(crate) fn new(seed: u64) -> Diagram {
        Diagram {
            canvas: Canvas::default(),
            history: History::default(),
            ids: Ids::new(seed),
            name: String::new(),
            dirty: false,
        }
    }

    /// Keeps the canvas as it is now for undo, then marks a change.
    pub(crate) fn checkpoint(&mut self, gesture: Option<u64>) {
        self.history.keep(&self.canvas, gesture);
        self.dirty = true;
    }

    /// Puts back the canvas kept by the last checkpoint.
    pub(crate) fn roll_back(&mut self) {
        if let Some(prev) = self.history.forget() {
            self.canvas = prev;
        }
    }

    /// The name to show, or "" when the diagram has none yet.
    pub(crate) fn shown_name(&self) -> &str {
        &self.name
    }

    /// Takes the document's own `losos.name` off its extra keys.
    pub(crate) fn adopt_name(&mut self, extra: &mut Map<String, Value>) {
        let Some(Value::Object(l)) = extra.get_mut("losos") else {
            return;
        };
        if let Some(n) = l.remove("name").as_ref().and_then(Value::as_str) {
            self.name = Text::cut(n.trim(), Limit::NameChars.get());
        }
        if l.is_empty() {
            extra.remove("losos");
        }
    }
}

/// Text helpers.
pub(crate) struct Text;

impl Text {
    /// The first `max` characters of `s`.
    pub(crate) fn cut(s: &str, max: usize) -> String {
        s.chars().take(max).collect()
    }
}
