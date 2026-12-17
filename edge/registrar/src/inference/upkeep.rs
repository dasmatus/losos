//! The groups' upkeep: one pass over every group that notes boxes gone and
//! back, restarts heads, and lets go of groups that broke or sit unused.

use std::collections::BTreeMap;

use super::{
    now_secs, skypilot_serve_down, skypilot_serve_endpoint, skypilot_serve_restart, Broken, Group,
    GroupState, Health, Inference, COOLDOWN_SECS, GRACE_SECS, IDLE_SECS, LOAD_SECS, MAX_RESTARTS,
    START_SECS,
};
use crate::meter::EndReason;

impl Inference {
    /// Look after the groups once: note boxes gone and back, start heads
    /// again, mark loaded heads ready, and let go of groups that broke or that
    /// nobody uses. `in_use` says whether a group still has buyers. Returns
    /// the groups that broke, whose buyers' meters end.
    pub async fn pass(
        &self,
        lenders: &[(String, u16, u64)],
        in_use: impl Fn(&str) -> bool,
    ) -> Vec<Broken> {
        let now = now_secs();
        let lent: BTreeMap<&str, u64> = lenders
            .iter()
            .map(|(id, _, mib)| (id.as_str(), *mib))
            .collect();
        let groups: Vec<Group> = self.saved.lock().await.groups.values().cloned().collect();
        let mut broken = Vec::new();
        let mut gone = Vec::new();
        let mut updated = Vec::new();
        for mut g in groups {
            let before = g.clone();
            for m in &g.members {
                if lent.get(m.tenant.as_str()).is_some_and(|mib| *mib >= m.mib) {
                    g.missing.remove(&m.tenant);
                } else {
                    g.missing.entry(m.tenant.clone()).or_insert(now);
                }
            }
            if g.missing
                .values()
                .any(|since| now.saturating_sub(*since) >= GRACE_SECS)
            {
                broken.push(Broken {
                    group: g.id.clone(),
                    reason: EndReason::GroupLeft,
                });
                gone.push((g.id.clone(), Vec::new()));
                continue;
            }
            if in_use(&g.id) {
                g.idle_since = None;
            } else if now.saturating_sub(*g.idle_since.get_or_insert(now)) >= IDLE_SECS {
                gone.push((g.id.clone(), Vec::new()));
                continue;
            }
            let health = self.health(&g.id).await;
            Self::follow_health(&mut g, health, now);
            if g.state == GroupState::Down && g.restarts >= MAX_RESTARTS {
                // It never came up, or keeps falling over: some box in it is
                // not serving what it claims. Its boxes sit out a while.
                broken.push(Broken {
                    group: g.id.clone(),
                    reason: EndReason::GroupFailed,
                });
                let members = g.members.iter().map(|m| m.tenant.clone()).collect();
                gone.push((g.id.clone(), members));
                continue;
            }
            if g.state == GroupState::Down && g.missing.is_empty() {
                self.restart(&mut g, now).await;
            }
            self.discover_endpoint(&mut g).await;
            if g != before {
                updated.push(g);
            }
        }
        if gone.is_empty() && updated.is_empty() {
            return broken;
        }
        self.let_go(gone, updated, now).await;
        broken
    }

    /// Move `group` along by what its head answered.
    fn follow_health(group: &mut Group, health: Health, now: u64) {
        let since_start = now.saturating_sub(group.started_at);
        match (group.state, health) {
            (GroupState::Loading | GroupState::Down, Health::Up) => {
                group.state = GroupState::Ready;
                group.restarts = 0;
            }
            (GroupState::Loading, Health::Dead) if since_start >= START_SECS => {
                group.state = GroupState::Down;
            }
            (GroupState::Loading, _) if since_start >= LOAD_SECS && group.missing.is_empty() => {
                group.state = GroupState::Down;
                group.restarts = MAX_RESTARTS;
            }
            (GroupState::Ready, Health::Dead | Health::Loading) => group.state = GroupState::Down,
            _ => {}
        }
    }

    /// Every box is back: start the group's head (or serve job) again.
    async fn restart(&self, group: &mut Group, now: u64) {
        if let Some(model) = self.model(&group.model) {
            let spec = Self::spec(model, &group.members);
            let restarted = if let Some(api) = &self.opts.skypilot_api {
                let up = skypilot_serve_restart(api, &group.id, &spec).await;
                if up.is_ok() {
                    group.endpoint = None;
                }
                up
            } else {
                self.heads.start(&group.id, &spec).await
            };
            match restarted {
                Ok(()) => {
                    group.state = GroupState::Loading;
                    group.started_at = now;
                    group.restarts += 1;
                }
                Err(e) => tracing::warn!("restarting group {}: {e}", group.id),
            }
        }
    }

    /// Best-effort endpoint discovery for SkyPilot-managed groups.
    async fn discover_endpoint(&self, group: &mut Group) {
        if let Some(api) = &self.opts.skypilot_api {
            if group.endpoint.is_none() || group.state != GroupState::Ready {
                let discovered = skypilot_serve_endpoint(api, &group.id).await;
                if group.endpoint != discovered {
                    group.endpoint = discovered;
                }
            }
        }
    }

    /// Stop the heads of the groups `gone`, cool their boxes down, and save
    /// the groups that changed.
    async fn let_go(&self, gone: Vec<(String, Vec<String>)>, updated: Vec<Group>, now: u64) {
        for (id, _) in &gone {
            if let Some(api) = &self.opts.skypilot_api {
                if let Err(e) = skypilot_serve_down(api, id).await {
                    tracing::warn!("stopping SkyPilot serve job for group {id}: {e}");
                }
            } else if let Err(e) = self.heads.stop(id).await {
                tracing::warn!("stopping group {id}: {e}");
            }
        }
        let mut saved = self.saved.lock().await;
        for (id, cool) in gone {
            saved.groups.remove(&id);
            for tenant in cool {
                saved.cooldown.insert(tenant, now + COOLDOWN_SECS);
            }
        }
        for g in updated {
            if let Some(slot) = saved.groups.get_mut(&g.id) {
                // A group a quote just reused keeps its newest state.
                *slot = g;
            }
        }
        self.save(&saved).await;
    }
}
