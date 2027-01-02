//! Which local edge gateway manages this box: the one an administrator
//! connected it to. There is no switch. Leaving the gateway
//! (`POST /api/edge/path` with no URL) is what ends it.

use super::Losos;
use crate::edge::{EdgeAnswer, EdgeStatus, Joining, ManagedByEdge, Manager, NotManageable};
use serde_json::{json, Value};

/// The gateway the box joined, as `GET /api/edge` shows it: which edge could
/// manage the box now (or why none can), the one it joined, whether that one
/// is the edge in use, and how far a box on its way into one is.
pub(crate) struct Managed;

impl Managed {
    pub(super) fn json<L: Losos>(
        appliance: &L,
        managed_by: Option<&str>,
        status: &EdgeStatus,
    ) -> Value {
        let (candidate, refused) = match Manager::candidate(status) {
            Ok(path) => (
                json!({ "name": path.name(), "url": path.url() }),
                Value::Null,
            ),
            Err(why) => (Value::Null, json!(why.word())),
        };
        json!({
            "candidate": candidate,
            "refused": refused,
            "managedBy": managed_by,
            "active": Manager::active(managed_by, status),
            "joining": Self::joining(appliance, managed_by, status),
        })
    }

    /// The gateway an administrator connected the box to and that does not
    /// manage it yet, with the word for what it waits for.
    fn joining<L: Losos>(appliance: &L, managed_by: Option<&str>, status: &EdgeStatus) -> Value {
        let picked: Vec<String> = appliance.edge_preferred().into_iter().collect();
        let Some(url) = Manager::joined(&picked, status) else {
            return Value::Null;
        };
        if managed_by == Some(url.as_str()) {
            return Value::Null;
        }
        // Taken, and written down with the next look at the answer.
        let word = match EdgeAnswer::joining(appliance.edge_answer().as_ref(), &url) {
            Joining::Done => Joining::Waiting,
            other => other,
        };
        json!({ "url": url, "state": word.word() })
    }

    /// Write down that the box joined the gateway in use: an administrator
    /// `picked` it, it took the box, and the box has an owner.
    ///
    /// # Errors
    /// When the state cannot be read or written.
    pub(crate) fn join<L: Losos>(
        appliance: &mut L,
        status: &EdgeStatus,
        picked: &[String],
    ) -> anyhow::Result<()> {
        // An older build let an official edge manage a box.
        let official = Manager::candidate(status) == Err(NotManageable::OfficialEdge);
        let state = appliance.load_state()?;
        if official && *state.managed_by() == status.path().as_ref().map(|path| path.url().clone())
        {
            return Self::leave(appliance);
        }
        let Some(url) = Manager::joined(picked, status) else {
            return Ok(());
        };
        let mut state = appliance.load_state()?;
        let settled = state.managed_by().as_ref() == Some(&url);
        // A box that only thinks it joined would lock its settings with
        // nobody to change them.
        let answer = appliance.edge_answer();
        let taken = EdgeAnswer::joining(answer.as_ref(), &url) == Joining::Done;
        if settled || !taken || !state.claimed() || state.erase().is_some() {
            return Ok(());
        }
        tracing::info!(edge = %url, "a local edge gateway took this box and manages it");
        state.set_managed_by(Some(url));
        appliance.save_state(&state)
    }

    /// Whether this box may take `after` in place of `before` without its
    /// gateway: not when that moves an option the gateway sets.
    ///
    /// # Errors
    /// [`ManagedByEdge`], or the state or the document cannot be read.
    pub(super) fn guard<L: Losos>(
        appliance: &mut L,
        before: &str,
        after: &str,
    ) -> anyhow::Result<()> {
        let state = appliance.load_state()?;
        let (Some(gateway), Some(doc)) = (state.managed_by(), appliance.read_options_doc()?) else {
            return Ok(());
        };
        match doc.managed_changes(before, after).first() {
            Some(name) => Err(ManagedByEdge::new(format!("losos.{name}"), gateway.clone()).into()),
            None => Ok(()),
        }
    }

    /// The box left its gateway.
    ///
    /// # Errors
    /// When the state cannot be read or written.
    pub(super) fn leave<L: Losos>(appliance: &mut L) -> anyhow::Result<()> {
        let mut state = appliance.load_state()?;
        if state.managed_by().is_none() {
            return Ok(());
        }
        state.set_managed_by(None);
        appliance.save_state(&state)
    }
}
