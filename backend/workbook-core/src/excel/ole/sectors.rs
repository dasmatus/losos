//! The sectors of a compound file: its FAT, and the streams chained in it.

use super::Le;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The reader of a file's sectors.
pub(super) struct Sectors;

impl Sectors {
    /// A stream's sectors joined, along its chain in the FAT.
    pub(super) fn chain(
        fat: &[u32],
        start: u32,
        size: usize,
        data: &[u8],
        cap: usize,
    ) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut at = start;
        let mut seen = BTreeSet::new();
        while at < 0xFFFF_FFF0 && seen.insert(at) {
            if seen.len() > cap {
                return Err("OLE stream is too long".to_string());
            }
            let begin = (at as usize + 1)
                .checked_mul(size)
                .ok_or_else(|| "bad OLE sector".to_string())?;
            let bytes = data
                .get(begin..begin + size)
                .ok_or_else(|| "OLE sector is out of range".to_string())?;
            out.extend_from_slice(bytes);
            if out.len() > cap * size {
                return Err("OLE stream is too large".to_string());
            }
            at = *fat
                .get(at as usize)
                .ok_or_else(|| "no FAT entry".to_string())?;
        }
        Ok(out)
    }

    /// The FAT, its sectors found through the DIFAT.
    pub(super) fn fat(bytes: &[u8], sector: usize, fat_count: usize) -> Result<Vec<u32>, String> {
        let mut difat = (0..109)
            .filter_map(|i| Le::new(bytes).u32(0x4C + i * 4).ok())
            .filter(|v| *v < 0xFFFF_FFF0)
            .collect::<Vec<_>>();
        let mut next_difat = Le::new(bytes).u32(0x4C + 109 * 4)?;
        let mut guard = 0;
        while next_difat < 0xFFFF_FFF0 && guard < 4096 {
            let begin = (next_difat as usize + 1) * sector;
            let s = bytes
                .get(begin..begin + sector)
                .ok_or_else(|| "DIFAT sector is out of range".to_string())?;
            for i in 0..sector / 4 - 1 {
                let v = Le::new(s).u32(i * 4)?;
                if v < 0xFFFF_FFF0 {
                    difat.push(v);
                }
            }
            next_difat = Le::new(s).u32(sector - 4)?;
            guard += 1;
        }
        let mut fat = Vec::new();
        for s in difat.into_iter().take(fat_count) {
            let begin = (s as usize + 1) * sector;
            let block = bytes
                .get(begin..begin + sector)
                .ok_or_else(|| "FAT sector is out of range".to_string())?;
            for i in 0..sector / 4 {
                fat.push(Le::new(block).u32(i * 4)?);
            }
        }
        Ok(fat)
    }
}
