//! What differs between two `overrides.nix` bodies, and the commit it gets.

use super::Overrides;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// One option whose assignment differs between two bodies.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(key), build)]
pub struct Change {
    /// The option, without `losos.`.
    key: String,
    /// `None` is "not assigned", which the module reads as the default.
    before: Option<String>,
    /// The value now, `None` when the line is gone.
    after: Option<String>,
}

impl Overrides<'_> {
    /// The assignments that differ in `new`, in the order `new` lists them,
    /// with the keys it dropped at the end.
    #[must_use]
    pub fn changes_to(self, new: &str) -> Vec<Change> {
        let before = self.assignments();
        let after = Overrides(new).assignments();
        let lookup = |set: &[(String, String)], key: &str| -> Option<String> {
            set.iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
        };
        let mut out = Vec::new();
        for (key, value) in &after {
            let was = lookup(&before, key);
            if was.as_deref() != Some(value) {
                out.push(Change {
                    key: key.clone(),
                    before: was,
                    after: Some(value.clone()),
                });
            }
        }
        for (key, value) in before {
            if lookup(&after, &key).is_none() {
                out.push(Change {
                    key,
                    before: Some(value),
                    after: None,
                });
            }
        }
        out
    }
}

/// The commit a change gets in the box's configuration repository.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(subject), parts)]
pub struct Commit {
    /// `Change hostName, cluster.enable`: at most three settings by name.
    subject: String,
    /// One `losos.<key>: before -> after` line per change.
    body: String,
}

impl Commit {
    /// The commit for `changes`. `title` is what the caller was asked to
    /// do: "Change" for an Apply, "Reset" for a factory reset.
    #[must_use]
    pub fn of(title: &str, changes: &[Change]) -> Self {
        let names: Vec<&str> = changes.iter().map(|change| change.key.as_str()).collect();
        let subject = match names.as_slice() {
            [] => format!("{title} settings (no assignment changed)"),
            [first, second, third, rest @ ..] if !rest.is_empty() => {
                format!("{title} {first}, {second}, {third} and {} more", rest.len())
            }
            few => format!("{title} {}", few.join(", ")),
        };
        let body = changes
            .iter()
            .map(|change| {
                format!(
                    "losos.{}: {} -> {}",
                    change.key,
                    change.before.as_deref().unwrap_or("(default)"),
                    change.after.as_deref().unwrap_or("(default)")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Commit { subject, body }
    }
}
