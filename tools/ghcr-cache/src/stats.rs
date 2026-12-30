//! Runtime counters and the HTML stats page.

use std::{
    fs,
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

use crate::cache::Cache;

/// Counters updated by the proxy as it serves requests.
pub struct Stats {
    started: Instant,
    cache_info: AtomicU64,
    narinfo_hits: AtomicU64,
    narinfo_misses: AtomicU64,
    nar_hits: AtomicU64,
    nar_misses: AtomicU64,
    not_found: AtomicU64,
    stats_pages: AtomicU64,
    pull_ok: AtomicU64,
    pull_fail: AtomicU64,
    pull_refused: AtomicU64,
}

impl Default for Stats {
    fn default() -> Self {
        Self::new()
    }
}

impl Stats {
    #[must_use]
    pub fn new() -> Stats {
        Stats {
            started: Instant::now(),
            cache_info: AtomicU64::new(0),
            narinfo_hits: AtomicU64::new(0),
            narinfo_misses: AtomicU64::new(0),
            nar_hits: AtomicU64::new(0),
            nar_misses: AtomicU64::new(0),
            not_found: AtomicU64::new(0),
            stats_pages: AtomicU64::new(0),
            pull_ok: AtomicU64::new(0),
            pull_fail: AtomicU64::new(0),
            pull_refused: AtomicU64::new(0),
        }
    }

    pub fn mark_cache_info(&self) {
        self.cache_info.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_narinfo_hit(&self) {
        self.narinfo_hits.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_narinfo_miss(&self) {
        self.narinfo_misses.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_nar_hit(&self) {
        self.nar_hits.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_nar_miss(&self) {
        self.nar_misses.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_not_found(&self) {
        self.not_found.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_stats_page(&self) {
        self.stats_pages.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_pull_ok(&self) {
        self.pull_ok.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_pull_fail(&self) {
        self.pull_fail.fetch_add(1, Ordering::Relaxed);
    }
    pub fn mark_pull_refused(&self) {
        self.pull_refused.fetch_add(1, Ordering::Relaxed);
    }

    /// Renders JSON stats for live updates.
    #[must_use]
    pub fn render_json(&self, cache: &Cache) -> String {
        let uptime = self.started.elapsed().as_secs();
        let cached = count_cached(cache);
        let info = self.cache_info.load(Ordering::Relaxed);
        let nih = self.narinfo_hits.load(Ordering::Relaxed);
        let nim = self.narinfo_misses.load(Ordering::Relaxed);
        let nh = self.nar_hits.load(Ordering::Relaxed);
        let nm = self.nar_misses.load(Ordering::Relaxed);
        let nf = self.not_found.load(Ordering::Relaxed);
        let pok = self.pull_ok.load(Ordering::Relaxed);
        let pf = self.pull_fail.load(Ordering::Relaxed);
        let pr = self.pull_refused.load(Ordering::Relaxed);
        let total = info + nih + nim + nh + nm + nf + self.stats_pages.load(Ordering::Relaxed);
        format!(
            "{{\"uptime\":{uptime},\"cached\":{cached},\"total\":{total},\"cache_info\":{info},\"narinfo_hit\":{nih},\"narinfo_miss\":{nim},\"nar_hit\":{nh},\"nar_miss\":{nm},\"not_found\":{nf},\"pull_ok\":{pok},\"pull_fail\":{pf},\"pull_refused\":{pr}}}"
        )
    }

    /// Renders the stats page for `cache`.
    #[must_use]
    pub fn render_html(&self, cache: &Cache) -> String {
        let config = cache.config();
        let repo = html_escape(config.repository());
        let dir = html_escape(config.cache_dir());
        let max_pulls = config.max_pulls();
        let timeout = config.pull_timeout_secs();
        let limit = config.failure_limit();
        let cooldown = config.cooldown_secs();
        let keep = config.keep_seconds();
        let json = self.render_json(cache);
        format!(
            r##"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>LosOS GHCR cache stats</title>
<style>
body{{font-family:system-ui,sans-serif;margin:2rem;line-height:1.4;max-width:64rem;color:#111}}
h1{{margin:0 0 .25rem}}p{{margin:.25rem 0}}.grid{{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:1rem}}
.card{{border:1px solid #ddd;border-radius:8px;padding:1rem}}table{{border-collapse:collapse;width:100%}}
th,td{{text-align:left;padding:.35rem .4rem;border-bottom:1px solid #eee}}th{{width:60%}}
code{{background:#f4f4f4;padding:.1rem .25rem}}.charts{{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:1rem;margin:1rem 0}}
svg{{width:100%;height:220px;background:#fafafa;border:1px solid #eee;border-radius:8px}}
.muted{{color:#555;font-size:.9rem}}
</style></head><body>
<h1>LosOS GHCR cache</h1>
<p class="muted">Live stats for the deployed GHCR-backed Nix binary cache proxy. Updates every 5 seconds.</p>
<div class="grid">
<div class="card"><h2>Cache</h2><table>
<tr><th>Repository</th><td><code>{repo}</code></td></tr>
<tr><th>Cache dir</th><td><code>{dir}</code></td></tr>
<tr><th>Uptime</th><td id="uptime">-</td></tr>
<tr><th>Cached artifacts</th><td id="cached">-</td></tr>
</table></div>
<div class="card"><h2>Requests</h2><table>
<tr><th>Total</th><td id="total">-</td></tr>
<tr><th>nix-cache-info</th><td id="cache_info">-</td></tr>
<tr><th>Narinfo hit</th><td id="narinfo_hit">-</td></tr>
<tr><th>Narinfo miss</th><td id="narinfo_miss">-</td></tr>
<tr><th>NAR hit</th><td id="nar_hit">-</td></tr>
<tr><th>NAR miss</th><td id="nar_miss">-</td></tr>
<tr><th>Not found</th><td id="not_found">-</td></tr>
</table></div>
<div class="card"><h2>Pulls</h2><table>
<tr><th>Succeeded</th><td id="pull_ok">-</td></tr>
<tr><th>Failed</th><td id="pull_fail">-</td></tr>
<tr><th>Refused (cooldown/saturated)</th><td id="pull_refused">-</td></tr>
<tr><th>Max concurrent pulls</th><td>{max_pulls}</td></tr>
<tr><th>Pull timeout</th><td>{timeout}s</td></tr>
<tr><th>Failure limit / cooldown</th><td>{limit} / {cooldown}s</td></tr>
<tr><th>Keep seconds</th><td>{keep}</td></tr>
</table></div>
</div>
<div class="charts">
<div class="card"><h2>Request mix</h2><svg id="bars" viewBox="0 0 600 220" preserveAspectRatio="none"></svg></div>
<div class="card"><h2>Requests over time</h2><svg id="line" viewBox="0 0 600 220" preserveAspectRatio="none"></svg></div>
</div>
<script>
const keys=["cache_info","narinfo_hit","narinfo_miss","nar_hit","nar_miss","not_found","pull_ok","pull_fail","pull_refused","total","uptime","cached"];
const barKeys=["cache_info","narinfo_hit","narinfo_miss","nar_hit","nar_miss","not_found"];
const labels={{cache_info:"info",narinfo_hit:"ni hit",narinfo_miss:"ni miss",nar_hit:"nar hit",nar_miss:"nar miss",not_found:"404"}};
const colors={{cache_info:"#4e79a7",narinfo_hit:"#59a14f",narinfo_miss:"#f28e2b",nar_hit:"#76b7b2",nar_miss:"#e15759",not_found:"#b07aa1"}};
let history=[];
function setStats(d){{keys.forEach(k=>{{const el=document.getElementById(k); if(el) el.textContent=k==="uptime"?d[k]+"s":d[k];}});}}
function drawBars(d){{const vals=barKeys.map(k=>d[k]||0); const max=Math.max(1,...vals); const w=90,g=10,h=170,y0=190; let out='<line x1="20" y1="190" x2="590" y2="190" stroke="#999"/>';
  vals.forEach((v,i)=>{{const bh=Math.round((v/max)*h); const x=20+i*(w+g); out+=`<rect x="${{x}}" y="${{y0-bh}}" width="${{w}}" height="${{bh}}" fill="${{colors[barKeys[i]]}}"></rect>`;
  out+=`<text x="${{x+w/2}}" y="210" text-anchor="middle" font-size="11">${{labels[barKeys[i]]}}</text>`;
  out+=`<text x="${{x+w/2}}" y="${{y0-bh-4}}" text-anchor="middle" font-size="11">${{v}}</text>`;}});
  document.getElementById('bars').innerHTML=out;}}
function drawLine(){{const w=560,h=160,x0=30,y0=190; const max=Math.max(1,...history.map(p=>p.total));
  let out='<line x1="30" y1="20" x2="30" y2="190" stroke="#999"/><line x1="30" y1="190" x2="590" y2="190" stroke="#999"/>';
  if(history.length>1){{const pts=history.map((p,i)=>{{const x=x0+(i*(w/(history.length-1))); const y=y0-((p.total/max)*h); return `${{x}},${{y}}`;}}).join(' ');
  out+=`<polyline fill="none" stroke="#4e79a7" stroke-width="2" points="${{pts}}"/>`;}}
  out+=`<text x="35" y="18" font-size="11" fill="#555">total requests</text><text x="560" y="18" font-size="11" fill="#555" text-anchor="end">${{history.length?history[history.length-1].total:0}}</text>`;
  document.getElementById('line').innerHTML=out;}}
function apply(d){{setStats(d); drawBars(d); history.push({{t:Date.now(),total:d.total||0}}); if(history.length>60) history.shift(); drawLine();}}
async function tick(){{try{{const r=await fetch('/stats.json',{{cache:'no-store'}}); if(r.ok) apply(await r.json());}}catch(_e){{}}}}
apply({json});
setInterval(tick,5000);
</script></body></html>"##
        )
    }
}

fn count_cached(cache: &Cache) -> usize {
    let root = cache.root_path();
    let Ok(entries) = fs::read_dir(root) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| {
            entry.path().is_file() && entry.file_name().to_string_lossy().ends_with(".narinfo")
        })
        .count()
}

fn html_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}
