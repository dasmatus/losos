//! Why a value is not one an option takes, as the key of a sentence.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_state_core::options::Editor;

use super::slip::Slip;

/// A sentence, and what goes into its `{name}` places.
pub(super) type Why = (&'static str, Vec<(&'static str, String)>);

/// The kind of value an option takes.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(super) struct Kind<'a> {
    editor: &'a Editor,
}

impl Kind<'_> {
    /// Agrees with lososd's gate, which is asked first.
    pub(super) fn refuses(self, raw: &str) -> Option<Why> {
        if raw.contains("${") {
            return Some((Slip::Interpolation.key(), Vec::new()));
        }
        self.editor.fits(raw).err()?;
        Some(self.why(raw))
    }

    fn why(self, raw: &str) -> Why {
        let plain = |slip: Slip| (slip.key(), Vec::new());
        match self.editor {
            Editor::Bool => plain(Slip::Bool),
            Editor::Str { .. } => plain(Slip::Text),
            Editor::Enum { values } => {
                let values = values.iter().map(|value| alloc::format!("\"{value}\""));
                let values: Vec<String> = values.collect();
                ("advanced.fit.oneOf", vec![("values", values.join(", "))])
            }
            Editor::List => plain(Slip::List),
            Editor::Float => ("advanced.fit.float", Vec::new()),
            Editor::Int { .. } if raw.parse::<i64>().is_err() => ("advanced.fit.int", Vec::new()),
            Editor::Int { min, max } => Self::bounds(*min, *max),
            Editor::Nullable { inner } => Kind::new(inner).why(raw),
            Editor::Opaque { .. } => plain(Slip::Opaque),
        }
    }

    fn bounds(min: Option<i64>, max: Option<i64>) -> Why {
        let hole = |name, bound: i64| (name, bound.to_string());
        match (min, max) {
            (Some(min), Some(max)) => (
                "advanced.fit.between",
                vec![hole("min", min), hole("max", max)],
            ),
            (Some(min), None) => ("advanced.fit.atLeast", vec![hole("min", min)]),
            (None, Some(max)) => ("advanced.fit.atMost", vec![hole("max", max)]),
            (None, None) => ("advanced.fit.int", Vec::new()),
        }
    }
}
