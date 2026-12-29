//! Staging layout: titled layers, the digest-named fallback, storing.

use std::{
    fs::{self, File},
    io::Read as _,
    path::Path,
};

use ghcr_cache_core::NarInfo;

use crate::cache::Cache;

impl Cache {
    /// Moves a pulled pair into the cache and rewrites its URL line.
    pub(crate) fn store_staged(&self, hash: &str, staging: &Path) -> bool {
        if !Self::ensure_titled(staging, hash) {
            return false;
        }
        let staged_info = staging.join(format!("{hash}.narinfo"));
        let Ok(text) = fs::read_to_string(&staged_info) else {
            return false;
        };
        let (Some(rewritten), Some(nar_name)) =
            (NarInfo::rewrite(&text, hash), NarInfo::nar_name(&text))
        else {
            return false;
        };
        let nar_source = staging.join(&nar_name);
        if !nar_source.is_file() {
            return false;
        }
        let nar_directory = self.cache_root().join("nar").join(hash);
        if fs::create_dir_all(&nar_directory).is_err() {
            return false;
        }
        if fs::rename(&nar_source, nar_directory.join(&nar_name)).is_err() {
            return false;
        }
        let temporary_info = self.cache_root().join(format!("{hash}.narinfo.tmp"));
        if fs::write(&temporary_info, rewritten).is_err() {
            return false;
        }
        if fs::rename(&temporary_info, self.narinfo_file(hash)).is_err() {
            let _removed = fs::remove_file(&temporary_info);
            return false;
        }
        self.clear_failure(hash);
        true
    }

    /// True when staging holds `<hash>.narinfo`; renames digest-named
    /// layers to their titles when the publisher left them untitled.
    fn ensure_titled(staging: &Path, hash: &str) -> bool {
        let expected = format!("{hash}.narinfo");
        let Ok(entries) = fs::read_dir(staging) else {
            return false;
        };
        let mut paths: Vec<std::path::PathBuf> = Vec::new();
        let mut narinfos: Vec<String> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("aria2"))
            {
                continue;
            }
            if name.ends_with(".narinfo") {
                narinfos.push(name);
            }
            paths.push(path);
        }
        if narinfos.len() == 1 && narinfos[0] == expected {
            return true;
        }
        let mut info_paths: Vec<std::path::PathBuf> = Vec::new();
        let mut blob_paths: Vec<std::path::PathBuf> = Vec::new();
        for path in paths {
            if Self::starts_with_store_path(&path) {
                info_paths.push(path);
            } else {
                blob_paths.push(path);
            }
        }
        if info_paths.len() != 1 || blob_paths.len() != 1 {
            return false;
        }
        let Ok(text) = fs::read_to_string(&info_paths[0]) else {
            return false;
        };
        let Some(nar_name) = NarInfo::nar_name(&text) else {
            return false;
        };
        fs::rename(&info_paths[0], staging.join(&expected)).is_ok()
            && fs::rename(&blob_paths[0], staging.join(&nar_name)).is_ok()
    }

    /// Whether the file begins with a narinfo's `StorePath:` line.
    fn starts_with_store_path(path: &Path) -> bool {
        let mut prefix = [0u8; 10];
        let Ok(mut file) = File::open(path) else {
            return false;
        };
        file.read_exact(&mut prefix).is_ok() && NarInfo::is_narinfo(&prefix)
    }
}
