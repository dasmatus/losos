//! Jobs for a LosOS Desktop computer joined to this box
//! (`losos_ctl::directory`): `runs-on: [losos-desktop, <computer>]`.

use crate::expr::{Loose, Scope};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// What a job on a company's desktop may do. Nothing else: no `run:`, no
/// other action, no container. The computer checks the same list again
/// before it does anything (LosOS Desktop's `losos-login-bridge manage`), so
/// a box that planned something else gets an error, not a shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopAction {
    Status,
    Update,
    Reboot,
    Channel,
    Lock,
    Unlock,
}

impl DesktopAction {
    fn all() -> [DesktopAction; 6] {
        [
            Self::Status,
            Self::Update,
            Self::Reboot,
            Self::Channel,
            Self::Lock,
            Self::Unlock,
        ]
    }

    /// What `uses:` calls it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Status => "losos/desktop-status",
            Self::Update => "losos/desktop-update",
            Self::Reboot => "losos/desktop-reboot",
            Self::Channel => "losos/desktop-channel",
            Self::Lock => "losos/desktop-lock",
            Self::Unlock => "losos/desktop-unlock",
        }
    }

    /// The one `with:` its step takes, and needs.
    #[must_use]
    pub fn takes(self) -> Option<&'static str> {
        match self {
            Self::Status | Self::Update | Self::Reboot => None,
            Self::Channel => Some("channel"),
            Self::Lock | Self::Unlock => Some("user"),
        }
    }

    fn find(uses: &str) -> Result<DesktopAction, String> {
        Self::all()
            .into_iter()
            .find(|action| action.name() == uses)
            .ok_or_else(|| {
                format!(
                    "a LosOS Desktop step uses one of {}",
                    Self::all().map(Self::name).join(", ")
                )
            })
    }

    /// Its `with:`, filled in and checked.
    fn arguments(self, with: &Map<String, Value>) -> Result<Map<String, Value>, String> {
        let action = self.name();
        let mut filled = Map::new();
        for (key, value) in with {
            let value = Loose::to_text(value);
            if self.takes() != Some(key.as_str()) {
                return Err(format!("{action} takes no {key}"));
            }
            if !Self::is_plain(&value) {
                return Err(format!(
                    "{key} is letters, digits, dots, dashes and underscores"
                ));
            }
            filled.insert(key.clone(), Value::String(value));
        }
        match self.takes() {
            Some(missing) if !filled.contains_key(missing) => {
                Err(format!("{action} needs with.{missing}"))
            }
            _ => Ok(filled),
        }
    }

    /// A `with:` value of a desktop step: a channel or an account name.
    fn is_plain(value: &str) -> bool {
        !value.is_empty()
            && value.len() <= 64
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    }
}

/// A desktop job's computer and its steps, worked out on this box: the
/// computer runs no expressions, so every `${{ }}` is filled in here.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct DesktopJob {
    computer: String,
    steps: Vec<Value>,
}

impl DesktopJob {
    /// The label of a job for a joined computer.
    #[must_use]
    pub fn label() -> &'static str {
        "losos-desktop"
    }

    /// `Ok(None)` when `labels` do not name `losos-desktop`.
    ///
    /// # Errors
    /// What such a job may not have, and in which step.
    pub fn read(
        labels: &[String],
        job: &Value,
        scope: &Scope<'_>,
    ) -> Result<Option<DesktopJob>, String> {
        let (desktop, others): (Vec<&String>, Vec<&String>) = labels
            .iter()
            .partition(|name| name.eq_ignore_ascii_case(Self::label()));
        if desktop.is_empty() {
            return Ok(None);
        }
        let [computer] = others.as_slice() else {
            return Err(format!(
                "runs-on: [{}, <computer>] names one joined computer; \
                 a matrix over computers reaches several",
                Self::label()
            ));
        };
        if job.get("container").is_some() || job.get("services").is_some() {
            return Err("a LosOS Desktop job has no container or services".into());
        }
        let steps = job
            .get("steps")
            .and_then(Value::as_array)
            .filter(|steps| !steps.is_empty())
            .ok_or("a LosOS Desktop job needs steps")?;
        let steps = steps
            .iter()
            .enumerate()
            .map(|(at, step)| Self::step(step, scope).map_err(|err| format!("steps[{at}]: {err}")))
            .collect::<Result<_, _>>()?;
        Ok(Some(DesktopJob {
            computer: (*computer).clone(),
            steps,
        }))
    }

    /// One step with its expressions filled in.
    fn step(step: &Value, scope: &Scope<'_>) -> Result<Value, String> {
        let fields = step.as_object().ok_or("a step is a mapping")?;
        if let Some(key) = fields
            .keys()
            .find(|key| !matches!(key.as_str(), "uses" | "with" | "name" | "id"))
        {
            return Err(format!(
                "a LosOS Desktop step takes only uses, with, name and id, not {key}"
            ));
        }
        let action = DesktopAction::find(&fields.get("uses").map_or_default(Loose::to_text))?;
        let with = match fields.get("with") {
            Some(with) => scope.interpolate_value(with)?,
            None => json!({}),
        };
        let with = with.as_object().ok_or("with is a mapping")?;
        let filled = action.arguments(with)?;
        let name = match fields.get("name") {
            Some(name) => scope.interpolate(&Loose::to_text(name))?,
            None => action.name().to_string(),
        };
        Ok(json!({ "uses": action.name(), "with": filled, "name": name }))
    }
}
