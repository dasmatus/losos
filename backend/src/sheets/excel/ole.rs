//! The OLE2 compound file around an `.xls`: its FAT, directory and the
//! `Workbook` stream, mini streams included.

use super::{chain, u16le, u32le, u64le, MAX_EXCEL};
use crate::cloud::convert::Index;
use std::collections::BTreeSet;

/// A start sector and a size, as a directory entry gives them.
type Stream = (u32, u64);

/// The compound file: its bytes, its sector size and its FAT.
pub(super) struct Ole<'a> {
    bytes: &'a [u8],
    sector: usize,
    fat: Vec<u32>,
}

impl<'a> Ole<'a> {
    /// Reads the `Workbook` stream out of an OLE2 compound file. Both regular
    /// and mini streams are handled; the directory walk is a bounded scan of
    /// directory sectors, not a recursive tree.
    pub(super) fn workbook(bytes: &'a [u8]) -> Result<Vec<u8>, String> {
        if bytes.len() < 512 || bytes[..8] != [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            return Err("not an OLE2 spreadsheet".to_string());
        }
        let shift = u16le(bytes, 0x1E)?;
        let mini_shift = u16le(bytes, 0x20)?;
        if !(7..=12).contains(&shift) || !(6..=10).contains(&mini_shift) {
            return Err("unsupported OLE sector size".to_string());
        }
        let sector = 1usize << shift;
        let mini = 1usize << mini_shift;
        let fat_count = u32le(bytes, 0x2C)? as usize;
        let dir_start = u32le(bytes, 0x30)?;
        let cutoff = u32le(bytes, 0x38)? as usize;
        let mini_fat_start = u32le(bytes, 0x3C)?;
        let mini_fat_count = u32le(bytes, 0x40)? as usize;
        if fat_count > 4096 || mini_fat_count > 4096 {
            return Err("too many OLE FAT sectors".to_string());
        }
        let fat = Self::fat(bytes, sector, fat_count)?;
        if fat.is_empty() {
            return Err("no OLE FAT".to_string());
        }
        let ole = Ole { bytes, sector, fat };
        let dir = chain(&ole.fat, dir_start, sector, bytes, 4096)?;
        let (found, root) = Self::entries(&dir)?;
        let (start, size) = found.ok_or_else(|| "no Workbook stream in the file".to_string())?;
        let size = usize::try_from(size).map_err(|_| "workbook stream is too large".to_string())?;
        if size > MAX_EXCEL.index() {
            return Err("workbook stream is too large".to_string());
        }
        if size >= cutoff {
            let mut data = chain(
                &ole.fat,
                start,
                sector,
                bytes,
                MAX_EXCEL.index() / sector + 1,
            )?;
            data.truncate(size);
            return Ok(data);
        }
        let (root_start, root_size) = root.ok_or_else(|| "no OLE root entry".to_string())?;
        let root_size = usize::try_from(root_size).map_err(|_| "bad root stream".to_string())?;
        let mut mini_stream = chain(
            &ole.fat,
            root_start,
            sector,
            bytes,
            MAX_EXCEL.index() / sector + 1,
        )?;
        mini_stream.truncate(root_size);
        let mini_fat = ole.mini_fat(mini_fat_start, mini_fat_count)?;
        Self::mini_chain(&mini_stream, &mini_fat, (start, size), mini)
    }

    /// The FAT, its sectors found through the DIFAT.
    fn fat(bytes: &[u8], sector: usize, fat_count: usize) -> Result<Vec<u32>, String> {
        let mut difat = (0..109)
            .filter_map(|i| u32le(bytes, 0x4C + i * 4).ok())
            .filter(|v| *v < 0xFFFF_FFF0)
            .collect::<Vec<_>>();
        let mut next_difat = u32le(bytes, 0x4C + 109 * 4)?;
        let mut guard = 0;
        while next_difat < 0xFFFF_FFF0 && guard < 4096 {
            let begin = (next_difat as usize + 1) * sector;
            let s = bytes
                .get(begin..begin + sector)
                .ok_or_else(|| "DIFAT sector is out of range".to_string())?;
            for i in 0..sector / 4 - 1 {
                let v = u32le(s, i * 4)?;
                if v < 0xFFFF_FFF0 {
                    difat.push(v);
                }
            }
            next_difat = u32le(s, sector - 4)?;
            guard += 1;
        }
        let mut fat = Vec::new();
        for s in difat.into_iter().take(fat_count) {
            let begin = (s as usize + 1) * sector;
            let block = bytes
                .get(begin..begin + sector)
                .ok_or_else(|| "FAT sector is out of range".to_string())?;
            for i in 0..sector / 4 {
                fat.push(u32le(block, i * 4)?);
            }
        }
        Ok(fat)
    }

    /// The `Workbook` stream and the root entry, if the directory has them.
    fn entries(dir: &[u8]) -> Result<(Option<Stream>, Option<Stream>), String> {
        let mut found: Option<Stream> = None;
        let mut root: Option<Stream> = None;
        for entry in dir.as_chunks::<128>().0 {
            let len = u16le(entry, 64)? as usize;
            if !(2..=64).contains(&len) {
                continue;
            }
            let utf16 = entry
                .get(..len - 2)
                .ok_or_else(|| "bad directory name".to_string())?;
            let name = String::from_utf16_lossy(
                &utf16
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_le_bytes(*c))
                    .collect::<Vec<_>>(),
            );
            let start = u32le(entry, 116)?;
            let size = u64le(entry, 120)?;
            let kind = entry.get(66).copied().unwrap_or(0);
            if kind == 5 && name == "Root Entry" {
                root = Some((start, size));
            }
            if kind == 2 && (name == "Workbook" || name == "Book") {
                found = Some((start, size));
            }
        }
        Ok((found, root))
    }

    /// The mini FAT, along its chain in the FAT.
    fn mini_fat(&self, mini_fat_start: u32, mini_fat_count: usize) -> Result<Vec<u32>, String> {
        let (bytes, sector, fat) = (self.bytes, self.sector, &self.fat);
        let mut mini_fat = Vec::new();
        let mut at = mini_fat_start;
        let mut guard = 0;
        while at < 0xFFFF_FFF0 && guard < mini_fat_count + 1 {
            let begin = (at as usize + 1) * sector;
            let block = bytes
                .get(begin..begin + sector)
                .ok_or_else(|| "mini FAT sector is out of range".to_string())?;
            for i in 0..sector / 4 {
                mini_fat.push(u32le(block, i * 4)?);
            }
            at = *fat
                .get(at as usize)
                .ok_or_else(|| "no mini FAT entry".to_string())?;
            guard += 1;
        }
        Ok(mini_fat)
    }

    /// A small stream, read along the mini FAT out of the root's mini stream.
    fn mini_chain(
        mini_stream: &[u8],
        mini_fat: &[u32],
        stream: (u32, usize),
        mini: usize,
    ) -> Result<Vec<u8>, String> {
        let (start, size) = stream;
        let mut at = start;
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        while at < 0xFFFF_FFF0 && seen.insert(at) {
            let begin = at as usize * mini;
            let s = mini_stream
                .get(begin..begin + mini)
                .ok_or_else(|| "mini sector is out of range".to_string())?;
            out.extend_from_slice(s);
            at = *mini_fat
                .get(at as usize)
                .ok_or_else(|| "no mini chain".to_string())?;
        }
        out.truncate(size);
        Ok(out)
    }
}
