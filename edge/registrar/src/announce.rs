//! `losos-registrar announce` — the appliance-side registration client.
//!
//! Reads its per-appliance token (0600, persisted via /var, provisioned out of
//! band), POSTs `/register` once on start, then `/heartbeat` on a cadence.
//! Stateless: a 404 (unknown appliance on the edge, e.g. after the edge's
//! registry was wiped) triggers a fresh `/register`. All failures retry with
//! capped, jittered backoff — the edge pruning only removes after TTL, so
//! brief network blips don't kill the route.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use miette::Result;
use tracing::warn;

use crate::action::Action;
use crate::opts::AnnounceOpts;

mod answer;
mod client;
mod dial;
mod requests;

use client::{Announcer, Beat};

/// First retry delay, and the value backoff resets to after a success.
const BACKOFF_MIN: Duration = Duration::from_secs(2);
/// Ceiling on the retry delay. Long enough not to hammer a down edge, short
/// enough that an appliance is back inside the heartbeat TTL soon after the
/// edge returns.
const BACKOFF_MAX: Duration = Duration::from_mins(1);
/// Give up on a single request after this long, so a black-holed edge cannot
/// stall the loop past its own backoff.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// TCP connect budget, separate from the whole-request budget: a connect that
/// hangs is the common failure when the edge VPS is unreachable.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// The MiB in the lend file, re-read every heartbeat: the file is there only
/// while the box's RPC server runs, so a stopped server lends nothing on the
/// next heartbeat.
pub async fn read_lend(file: Option<&str>) -> Option<u64> {
    let text = tokio::fs::read_to_string(file?).await.ok()?;
    text.trim().parse::<u64>().ok().filter(|mib| *mib > 0)
}

/// The pass in `file`, re-read every time: lososd refreshes it every few
/// minutes. A missing, unreadable or empty file is no pass, quietly; the
/// edge only uses it for custom domains behind a local edge.
async fn read_pass(file: Option<&str>) -> Option<String> {
    let text = tokio::fs::read_to_string(file?).await.ok()?;
    let text = text.trim();
    crate::routes::well_formed_pass(text).then(|| text.to_string())
}

/// Leave the hostname the edge refused as another box's in `file`, for
/// lososd to draw a new one. Best effort: the loop keeps retrying either way.
async fn refused(file: Option<&str>, hostname: &str) {
    let Some(file) = file else { return };
    let path = std::path::Path::new(file);
    if let Some(dir) = path.parent() {
        let _ = tokio::fs::create_dir_all(dir).await;
    }
    if let Err(e) = tokio::fs::write(path, format!("{hostname}\n")).await {
        warn!(target: Action::Register.target(), "could not record the refused name in {file}: {e}");
    }
}

/// The `announce` subcommand: register this box, then keep heartbeating.
/// # Errors
/// When the HTTP client cannot be built.
pub async fn run(opts: AnnounceOpts) -> Result<()> {
    let announcer = Announcer::new(&opts).await?;
    let mut backoff = BACKOFF_MIN;
    let mut registered = false;
    // Tracked separately from `registered`: a heartbeat that fails for a
    // *transport* reason leaves us registered on the edge but out of contact,
    // and retrying that at the full heartbeat cadence is what made N
    // appliances re-converge in lockstep after an edge restart.
    let mut healthy = false;

    loop {
        let pass = read_pass(opts.relay_pass_file().as_deref()).await;
        if !registered && announcer.register(pass.as_deref()).await {
            registered = true;
            healthy = true;
            backoff = BACKOFF_MIN;
        }
        if registered {
            match announcer.heartbeat(pass.as_deref()).await {
                Beat::Taken => {
                    healthy = true;
                    backoff = BACKOFF_MIN;
                }
                Beat::Unknown => {
                    registered = false;
                    healthy = false;
                }
                Beat::Failed => healthy = false,
            }
        }

        // Backoff now covers consecutive *heartbeat* failures too, not just
        // registration. Without it every appliance kept hammering a struggling
        // edge at its full heartbeat cadence, and — because they all retried
        // on the same fixed period — they stayed in lockstep, re-converging as
        // one thundering herd the moment the edge came back.
        let sleep = if healthy {
            opts.heartbeat_interval()
        } else {
            jitter(backoff)
        };
        announcer.rest(sleep).await;
        if !healthy {
            backoff = (backoff * 2).min(BACKOFF_MAX);
        }
    }
}

/// The addresses in a heartbeat's answer, as the file keeps them: only
/// names that look right, `None` when there are none.
#[must_use]
pub fn hidden_from_answer(body: Option<&str>) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct Answer {
        #[serde(default)]
        hidden: Option<crate::hidden::Addresses>,
    }
    let a = serde_json::from_str::<Answer>(body?)
        .ok()?
        .hidden?
        .checked();
    if a.is_empty() {
        return None;
    }
    serde_json::to_string(&a).ok().map(|mut text| {
        text.push('\n');
        text
    })
}

/// Keep the edge's addresses for this box in `file` for `LosOS` Login and the
/// Network page, or remove it when the edge makes none. Written only when
/// it changes, since a path unit watches it.
async fn record_hidden(file: &str, body: Option<&str>) -> std::io::Result<()> {
    let path = std::path::Path::new(file);
    match hidden_from_answer(body) {
        None => match tokio::fs::remove_file(path).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
        Some(text) => {
            if tokio::fs::read_to_string(path).await.ok().as_deref() == Some(text.as_str()) {
                return Ok(());
            }
            if let Some(dir) = path.parent() {
                tokio::fs::create_dir_all(dir).await?;
            }
            let tmp = path.with_extension("json.tmp");
            tokio::fs::write(&tmp, text).await?;
            tokio::fs::rename(&tmp, path).await
        }
    }
}

/// Spread a retry delay over `[75%, 125%]` of `base` so a fleet that failed
/// together does not retry together.
///
/// The source is the clock's sub-second component rather than a PRNG: it costs
/// no dependency, and it differs across appliances (which boot at different
/// times) and across successive retries (which happen at different instants),
/// which is the entire requirement. Nothing here is security-relevant.
///
/// Shared with [`crate::join`], whose backoff wants the same anti-lockstep
/// property for the same reason: a rack of appliances rebooted together would
/// otherwise hit `/cluster/join` in unison.
pub(crate) fn jitter(base: Duration) -> Duration {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::from(d.subsec_nanos()));
    // 0..=50 percent, added to a 75% floor.
    let spread = nanos % 51;
    let millis = u64::try_from(base.as_millis()).unwrap_or(u64::MAX);
    Duration::from_millis(millis.saturating_mul(75 + spread) / 100)
}
