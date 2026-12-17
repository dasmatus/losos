//! Edge failover for hivemind (`backend/hivemind-server`): while a box is
//! too busy to serve its people, or its heartbeat is late, its names go to
//! a paired standby instead, and back once it has been calm a while.
//!
//! A box says in its heartbeat how loaded it is and, under `hive`, its
//! hivemind key, whether it shares its storage (only such a box may stand
//! in) and the keys it is paired with. A standby is chosen only where both
//! boxes list each other, the standby is calm itself and holds a
//! certificate for the home's name, so the edge still routes by SNI and
//! never reads the traffic. Among those, the pick is a rendezvous hash of
//! the home's id, so every edge picks the same standby.

use std::collections::HashMap;
use std::time::Instant;

use sha3::{Digest, Sha3_256};
use tokio::sync::Mutex;

use crate::config::TenantView;

mod hive;
pub use hive::{Hive, Limit};

#[derive(Debug, Clone)]
struct Seen {
    hive: Hive,
    last: Instant,
    busy_since: Option<Instant>,
    calm_since: Option<Instant>,
    away_to: Option<String>,
}

/// The edge's live picture of who stands in for whom. Never written to
/// disk: after a restart every box is home until it says otherwise.
#[derive(Debug, Default)]
pub struct Failover {
    seen: Mutex<HashMap<String, Seen>>,
}

impl Failover {
    /// Take one heartbeat: `load` per core in hundredths, `hive` if the box
    /// runs hivemind.
    pub async fn record(&self, id: &str, load: Option<u32>, hive: Option<Hive>, now: Instant) {
        let mut seen = self.seen.lock().await;
        let Some(hive) = hive else {
            seen.remove(id);
            return;
        };
        let entry = seen.entry(id.to_string()).or_insert_with(|| Seen {
            hive: hive.clone(),
            last: now,
            busy_since: None,
            calm_since: Some(now),
            away_to: None,
        });
        entry.hive = hive;
        entry.last = now;
        if u64::from(load.unwrap_or(0)) > Limit::BusyLoad.value() {
            entry.busy_since.get_or_insert(now);
            entry.calm_since = None;
        } else {
            entry.calm_since.get_or_insert(now);
            entry.busy_since = None;
        }
    }

    /// Point each away home's passthrough names at its standby's tunnel
    /// (`TenantView::serve_port`), and every other box at its own.
    pub async fn apply(&self, live: &mut [TenantView], now: Instant) {
        let plan = self.plan(live, now).await;
        let ports: HashMap<String, u16> =
            live.iter().map(|t| (t.id.clone(), t.tunnel_port)).collect();
        for t in live.iter_mut() {
            t.serve_port = plan.get(&t.id).and_then(|s| ports.get(s)).copied();
        }
    }

    /// Which standby serves each home that is away now: home id to standby id.
    async fn plan(&self, live: &[TenantView], now: Instant) -> HashMap<String, String> {
        let mut seen = self.seen.lock().await;
        let late = Limit::LateSeconds.secs();
        let away = |s: &Seen| {
            now.duration_since(s.last) > late
                || s.busy_since
                    .is_some_and(|b| now.duration_since(b) >= Limit::BusySeconds.secs())
        };
        let calm = |s: &Seen| {
            now.duration_since(s.last) <= late
                && s.calm_since
                    .is_some_and(|c| now.duration_since(c) >= Limit::CalmSeconds.secs())
        };
        let snapshot = seen.clone();
        let mut plan = HashMap::new();
        for home in live {
            let Some(me) = seen.get_mut(&home.id) else {
                continue;
            };
            let wants_away = if me.away_to.is_some() {
                !calm(me)
            } else {
                away(me)
            };
            if !wants_away {
                me.away_to = None;
                continue;
            }
            let pick = Self::pick(home, &me.hive, live, &snapshot, |s| !away(s));
            me.away_to.clone_from(&pick);
            if let Some(standby) = pick {
                plan.insert(home.id.clone(), standby);
            }
        }
        plan
    }

    /// While `id` is busy, the keys of the standbys it could be moved to,
    /// for its hivemind to hand people's heads to ahead of the move.
    pub async fn candidates(&self, id: &str) -> Vec<String> {
        let seen = self.seen.lock().await;
        let Some(home) = seen.get(id).filter(|s| s.busy_since.is_some()) else {
            return Vec::new();
        };
        let mut keys: Vec<String> = seen
            .values()
            .filter(|s| Self::paired(&home.hive, &s.hive))
            .map(|s| s.hive.key.clone())
            .collect();
        keys.sort();
        keys
    }

    fn paired(home: &Hive, standby: &Hive) -> bool {
        standby.standby
            && standby.key != home.key
            && home.peers.contains(&standby.key)
            && standby.peers.contains(&home.key)
    }

    fn pick(
        home: &TenantView,
        hive: &Hive,
        live: &[TenantView],
        seen: &HashMap<String, Seen>,
        fit: impl Fn(&Seen) -> bool,
    ) -> Option<String> {
        live.iter()
            .filter(|t| t.id != home.id)
            .filter(|t| Self::holds(t, &home.hostname))
            .filter(|t| {
                seen.get(&t.id)
                    .is_some_and(|s| fit(s) && Self::paired(hive, &s.hive))
            })
            .max_by_key(|t| Self::score(&home.id, &t.id))
            .map(|t| t.id.clone())
    }

    fn holds(standby: &TenantView, name: &str) -> bool {
        standby
            .tls
            .as_ref()
            .is_some_and(|names| names.iter().any(|n| n.eq_ignore_ascii_case(name)))
    }

    fn score(home: &str, standby: &str) -> [u8; 32] {
        let mut h = Sha3_256::new();
        h.update(home.as_bytes());
        h.update([0]);
        h.update(standby.as_bytes());
        h.finalize().into()
    }
}
