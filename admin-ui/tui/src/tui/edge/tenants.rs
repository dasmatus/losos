//! The boxes an edge serves, as a table.

use super::super::model::Span;
use super::super::panes::cell;
use super::EdgePane;
use crate::i18n::{format_ago, t};
use crate::num::Float;
use crate::num::Whole;
use crate::theme::C;
use crate::tr;
use num_traits::ToPrimitive;
use serde_json::Value;

impl EdgePane {
    /// Seconds since the tenant's last heartbeat, from whichever field the edge
    /// sent.
    #[must_use]
    pub fn heartbeat_ago(tenant: &Value, now: f64) -> Option<f64> {
        for field in ["seenAgoSecs", "seen_ago_secs", "lastSeenSecs"] {
            if let Some(ago) = tenant[field].as_f64() {
                return Some(ago);
            }
        }
        let at = ["lastHeartbeat", "lastSeen", "last_heartbeat"]
            .iter()
            .map(|f| &tenant[*f])
            .find(|v| !v.is_null())?;
        if let Some(secs) = at.as_f64() {
            return Some((now - secs).max(0.0));
        }
        let parsed = chrono::DateTime::parse_from_rfc3339(at.as_str()?).ok()?;
        Some((now - parsed.timestamp().to_f64().unwrap_or_default()).max(0.0))
    }

    pub(super) fn tenant_table(tenants: &[Value], cols: usize, now: f64) -> Vec<Vec<Span>> {
        let room = cols.saturating_sub(4).float();
        let id_w = (room * 0.3).floor().saturating_usize().max(12);
        let host_w = (room * 0.4).floor().saturating_usize().max(12);
        let mut lines = vec![vec![
            Span::raw("  "),
            Span::new(cell(&t("tui.edge.tenant"), id_w), C::Muted).bold(),
            Span::new(cell(&t("tui.edge.hostname"), host_w), C::Muted).bold(),
            Span::new(t("tui.edge.heartbeat"), C::Muted).bold(),
        ]];
        for tenant in tenants {
            let ago = EdgePane::heartbeat_ago(tenant, now);
            let fresh = ago.is_some_and(|a| a < 120.0);
            let id = EdgePane::text_of(&tenant["id"])
                .or_else(|| EdgePane::text_of(&tenant["name"]))
                .unwrap_or_else(|| "-".into());
            lines.push(vec![
                Span::raw("  "),
                Span::new(cell(&id, id_w), C::Ink),
                Span::new(
                    cell(
                        &EdgePane::text_of(&tenant["hostname"]).unwrap_or_else(|| "-".into()),
                        host_w,
                    ),
                    C::Muted,
                ),
                Span::new(
                    if fresh { "● " } else { "○ " },
                    if fresh { C::Ok } else { C::Warn },
                ),
                Span::new(
                    match ago {
                        Some(a) => tr!("tui.edge.ago", ago = format_ago(a)),
                        None => "-".into(),
                    },
                    if fresh { C::Ink } else { C::Warn },
                ),
            ]);
        }
        lines
    }
}
