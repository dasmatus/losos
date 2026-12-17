//! Drawing a picked name again when another box holds it.
//!
//! Two signs say so. On the LAN, systemd-resolved hears another box answer
//! for `<name>.local` and publishes this one under a suffixed name instead.
//! On an edge, `/register` answers 409 and `losos-registrar announce` writes
//! the refused hostname to a file (modules/proxy.nix). The scanner thread in
//! `crate::io_backend` reads both and hands them to [`Sighting::settle`].

use super::HostName;
use crate::losos::Losos;
use crate::model::RebuildState;

/// How often the box may draw its name again on its own. Anything on the LAN
/// can answer for `<name>.local`; without a pace, one that answers for every
/// name would keep a two-core box rebuilding.
#[derive(Debug, Clone, Copy)]
enum Pace {
    Daily,
}

impl Pace {
    fn seconds(self) -> u64 {
        match self {
            Pace::Daily => 86_400,
        }
    }

    /// Whether a redraw at `last` still holds the next one back at `now`.
    fn holds(self, last: Option<u64>, now: u64) -> bool {
        last.is_some_and(|at| now.saturating_sub(at) < self.seconds())
    }
}

/// What the box sees of its own name, read fresh on each scan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sighting {
    /// The running system's host name, `/etc/hostname`.
    pub running: String,
    /// The name systemd-resolved publishes on the LAN (`LLMNRHostname`).
    pub published: Option<String>,
    /// The hostname an edge refused as held by another box.
    pub refused: Option<String>,
}

impl Sighting {
    /// Whether another box holds the running name, on the LAN or on an edge.
    pub(crate) fn clashes(&self) -> bool {
        let on_lan = self
            .published
            .as_deref()
            .is_some_and(|p| !p.is_empty() && p != self.running);
        let on_edge = self.refused.as_deref().is_some_and(|r| {
            r == self.running
                || r.strip_prefix(&self.running)
                    .is_some_and(|rest| rest.starts_with('.'))
        });
        on_lan || on_edge
    }

    /// Draw a new name and rebuild when the running name clashes, is one the
    /// box picked, and nobody chose it. `None` when nothing is to be done:
    /// no clash, a chosen name, a rename already on its way, a busy box, or
    /// a redraw less than a day ago (the box keeps answering as before).
    pub(crate) fn settle<L: Losos>(&self, l: &mut L) -> anyhow::Result<Option<HostName>> {
        if !self.clashes() {
            return Ok(None);
        }
        let state = l.load_state()?;
        let busy = state.erase.is_some()
            || state
                .rebuild
                .as_ref()
                .is_some_and(|rb| rb.state == RebuildState::Building);
        let before = l.read_overrides()?;
        let current = HostName::read_from(&before);
        // A rename written but not yet running (or a rebuild that failed)
        // waits: the running system still answers as the old name.
        if busy || state.host_name_chosen || current.0 != self.running || !current.is_picked() {
            return Ok(None);
        }
        let now = l.now();
        if Pace::Daily.holds(state.host_name_redrawn_at, now) {
            tracing::debug!(name = %current.0, "another box holds this name; redrawn less than a day ago, so kept");
            return Ok(None);
        }
        let next = current.pick_besides(&mut rand::thread_rng());
        let body = next.write_into(&before);
        l.write_overrides(&body)?;
        crate::losos::commit_settings(l, "Rename", &before, &body);
        let mut state = l.load_state()?;
        state.host_name_redrawn_at = Some(now);
        l.save_state(&state)?;
        let message = format!(
            "another box holds {}: this box is now {} ({}.local), rebuild started",
            current.0, next.0, next.0
        );
        crate::losos::queue_rebuild(l, &message)?;
        Ok(Some(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeLosos;
    use crate::overrides::DEFAULT_OVERRIDES_NIX;

    fn named(name: &str) -> FakeLosos {
        let mut f = FakeLosos::new();
        let text = HostName(name.to_string()).write_into(DEFAULT_OVERRIDES_NIX);
        f.config = text.lines().map(str::to_string).collect();
        f
    }

    fn lan(running: &str, published: &str) -> Sighting {
        Sighting {
            running: running.to_string(),
            published: Some(published.to_string()),
            refused: None,
        }
    }

    #[test]
    fn a_clash_is_a_suffixed_lan_name_or_a_refused_edge_name() {
        assert!(!lan("calm-losos", "calm-losos").clashes());
        assert!(lan("calm-losos", "calm-losos3").clashes());
        let edge = |refused: &str| Sighting {
            running: "calm-losos".to_string(),
            published: None,
            refused: Some(refused.to_string()),
        };
        assert!(edge("calm-losos.losos.cfd").clashes());
        assert!(edge("calm-losos").clashes());
        assert!(!edge("calm-losos-two.losos.cfd").clashes());
        assert!(!edge("kitchen.losos.cfd").clashes());
    }

    #[test]
    fn a_picked_name_that_clashes_is_drawn_again_and_rebuilt() {
        let mut f = named("calm-losos");
        let next = lan("calm-losos", "calm-losos2")
            .settle(&mut f)
            .unwrap()
            .unwrap();
        assert!(next.is_picked() && next.0 != "calm-losos", "{next:?}");
        assert_eq!(HostName::read_from(&f.read_overrides().unwrap()), next);
        assert!(f
            .state
            .rebuild
            .as_ref()
            .is_some_and(|rb| rb.state == RebuildState::Building && rb.message.contains(&next.0)));
        assert_eq!(f.state.host_name_redrawn_at, Some(f.clock));
    }

    #[test]
    fn a_name_is_drawn_again_at_most_once_a_day() {
        let mut f = named("calm-losos");
        f.state.host_name_redrawn_at = Some(f.clock - 3_600);
        assert_eq!(
            lan("calm-losos", "calm-losos2").settle(&mut f).unwrap(),
            None
        );
        assert!(f.state.rebuild.is_none());
        f.state.host_name_redrawn_at = Some(f.clock - 86_400);
        assert!(lan("calm-losos", "calm-losos2")
            .settle(&mut f)
            .unwrap()
            .is_some());
    }

    #[test]
    fn a_chosen_stock_or_pending_name_is_kept() {
        let mut chosen = named("calm-losos");
        chosen.state.host_name_chosen = true;
        assert_eq!(
            lan("calm-losos", "calm-losos2")
                .settle(&mut chosen)
                .unwrap(),
            None
        );
        let mut stock = named("losos");
        assert_eq!(lan("losos", "losos2").settle(&mut stock).unwrap(), None);
        let mut typed = named("kitchen");
        assert_eq!(lan("kitchen", "kitchen2").settle(&mut typed).unwrap(), None);
        let mut pending = named("quiet-losos");
        assert_eq!(
            lan("calm-losos", "calm-losos2")
                .settle(&mut pending)
                .unwrap(),
            None
        );
        for f in [chosen, stock, typed, pending] {
            assert!(f.state.rebuild.is_none());
        }
    }
}
