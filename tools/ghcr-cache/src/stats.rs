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

    pub fn mark_cache_info(&self) { self.cache_info.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_narinfo_hit(&self) { self.narinfo_hits.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_narinfo_miss(&self) { self.narinfo_misses.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_nar_hit(&self) { self.nar_hits.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_nar_miss(&self) { self.nar_misses.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_not_found(&self) { self.not_found.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_stats_page(&self) { self.stats_pages.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_pull_ok(&self) { self.pull_ok.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_pull_fail(&self) { self.pull_fail.fetch_add(1, Ordering::Relaxed); }
    pub fn mark_pull_refused(&self) { self.pull_refused.fetch_add(1, Ordering::Relaxed); }

    /// Renders the stats page for `cache`.
    #[must_use]
    pub fn render_html(&self, cache: &Cache) -> String {
        let uptime = self.started.elapsed().as_secs();
        let cached = count_cached(cache);
        let config = cache.config();
        let repo = html_escape(config.repository());
        let dir = html_escape(config.cache_dir());
        let info = self.cache_info.load(Ordering::Relaxed);
        let nih = self.narinfo_hits.load(Ordering::Relaxed);
        let nim = self.narinfo_misses.load(Ordering::Relaxed);
        let nh = self.nar_hits.load(Ordering::Relaxed);
        let nm = self.nar_misses.load(Ordering::Relaxed);
        let nf = self.not_found.load(Ordering::Relaxed);
        let sp = self.stats_pages.load(Ordering::Relaxed);
        let pok = self.pull_ok.load(Ordering::Relaxed);
        let pf = self.pull_fail.load(Ordering::Relaxed);
        let pr = self.pull_refused.load(Ordering::Relaxed);
        let total = info + nih + nim + nh + nm + nf + sp;
        let max_pulls = config.max_pulls();
        let timeout = config.pull_timeout_secs();
        let limit = config.failure_limit();
        let cooldown = config.cooldown_secs();
        let keep = config.keep_seconds();
        format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>LosOS GHCR cache stats</title>\
<style>body{{font-family:system-ui,sans-serif;margin:2rem;line-height:1.4;max-width:52rem}}\
h1{{margin:0 0 .25rem}}p{{margin:.25rem 0}}table{{border-collapse:collapse;margin:1rem 0;width:100%}}\
th,td{{text-align:left;padding:.35rem .6rem;border-bottom:1px solid #ccc}}\
th{{width:40%}}code{{background:#f4f4f4;padding:.1rem .25rem}}</style></head><body>\
<h1>LosOS GHCR cache</h1>\
<p>Stats for the deployed GHCR-backed Nix binary cache proxy. No JavaScript.</p>\
<table><tr><th>Repository</th><td><code>{repo}</code></td></tr>\
<tr><th>Cache dir</th><td><code>{dir}</code></td></tr>\
<tr><th>Uptime</th><td>{uptime}s</td></tr>\
<tr><th>Cached artifacts</th><td>{cached}</td></tr></table>\
<h2>Requests</h2><table>\
<tr><th>Total</th><td>{total}</td></tr>\
<tr><th>nix-cache-info</th><td>{info}</td></tr>\
<tr><th>Narinfo hit</th><td>{nih}</td></tr>\
<tr><th>Narinfo miss</th><td>{nim}</td></tr>\
<tr><th>NAR hit</th><td>{nh}</td></tr>\
<tr><th>NAR miss</th><td>{nm}</td></tr>\
<tr><th>Stats page</th><td>{sp}</td></tr>\
<tr><th>Not found</th><td>{nf}</td></tr></table>\
<h2>Pulls</h2><table>\
<tr><th>Succeeded</th><td>{pok}</td></tr>\
<tr><th>Failed</th><td>{pf}</td></tr>\
<tr><th>Refused (cooldown/saturated)</th><td>{pr}</td></tr>\
<tr><th>Max concurrent pulls</th><td>{max_pulls}</td></tr>\
<tr><th>Pull timeout</th><td>{timeout}s</td></tr>\
<tr><th>Failure limit / cooldown</th><td>{limit} / {cooldown}s</td></tr>\
<tr><th>Keep seconds</th><td>{keep}</td></tr></table>\
</body></html>"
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
