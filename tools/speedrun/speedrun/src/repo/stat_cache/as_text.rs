//! The cache of file states, read from text.

use super::{StatCache, StatCacheText, StatEntry};
use crate::prelude::*;
use speedrun_core::hash::ObjectId;

impl StatCacheText for str {
    fn parse_stat_text(&self) -> StatCache {
        let mut out = StatCache::default();
        for line in self.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() != 5 {
                continue;
            }
            let (Ok(size), Ok(mtime), Ok(mode), Ok(blob)) = (
                f[1].parse::<u64>(),
                f[2].parse::<i128>(),
                u32::from_str_radix(f[3], 8)
                    .map_err(|_| ())
                    .and_then(|b| Mode::from_bits(b).map_err(|_| ())),
                ObjectId::from_hex(f[4]),
            ) else {
                continue;
            };
            out.entries.insert(
                f[0].to_string(),
                StatEntry {
                    size,
                    mtime_ns: mtime,
                    mode,
                    blob,
                },
            );
        }
        out
    }
}
