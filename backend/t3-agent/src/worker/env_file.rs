//! Reading, writing and listing files for the edge.

use std::io::SeekFrom;

use losos_t3_core::{DirEntry, EnvAnswer, EnvLimit};
use tokio::io::{AsyncReadExt as _, AsyncSeekExt as _};

use super::env::EnvRunner;
use crate::home::Home;

impl EnvRunner {
    pub(super) async fn read_file(
        home: &Home,
        path: &str,
        offset: Option<u64>,
        limit: Option<u32>,
    ) -> EnvAnswer {
        let place = match Self::place(home, path) {
            Ok(place) => place,
            Err(answer) => return answer,
        };
        let mut file = match tokio::fs::File::open(&place).await {
            Ok(file) => file,
            Err(error) => return Self::failed(format!("{}: {error}", place.display())),
        };
        let size = match file.metadata().await {
            Ok(metadata) => metadata.len(),
            Err(error) => return Self::failed(format!("{}: {error}", place.display())),
        };
        let offset = offset.unwrap_or(0);
        if let Err(error) = file.seek(SeekFrom::Start(offset)).await {
            return Self::failed(format!("{}: {error}", place.display()));
        }
        let most = EnvLimit::Read.value();
        let limit = limit
            .map_or(most, |value| usize::try_from(value).unwrap_or(usize::MAX))
            .clamp(1, most);
        let mut bytes = Vec::new();
        let mut limited = file.take(u64::try_from(limit).unwrap_or(u64::MAX));
        let read = match limited.read_to_end(&mut bytes).await {
            Ok(read) => read,
            Err(error) => return Self::failed(format!("{}: {error}", place.display())),
        };
        let read = u64::try_from(read).unwrap_or(u64::MAX);
        EnvAnswer::ReadFile {
            content: String::from_utf8_lossy(&bytes).into_owned(),
            size,
            offset,
            truncated: offset.saturating_add(read) < size,
        }
    }

    pub(super) async fn write_file(
        home: &Home,
        path: &str,
        content: &str,
        create_dirs: Option<bool>,
    ) -> EnvAnswer {
        if content.len() > EnvLimit::Write.value() {
            return Self::failed("the content is too long");
        }
        let place = match Self::place(home, path) {
            Ok(place) => place,
            Err(answer) => return answer,
        };
        if create_dirs == Some(true) {
            if let Some(parent) = place.parent() {
                if let Err(error) = tokio::fs::create_dir_all(parent).await {
                    return Self::failed(format!("{}: {error}", parent.display()));
                }
            }
        }
        if let Err(error) = tokio::fs::write(&place, content.as_bytes()).await {
            return Self::failed(format!("{}: {error}", place.display()));
        }
        EnvAnswer::WriteFile {
            bytes: content.len(),
        }
    }

    pub(super) async fn list_dir(home: &Home, path: &str) -> EnvAnswer {
        let place = match Self::place(home, path) {
            Ok(place) => place,
            Err(answer) => return answer,
        };
        let mut listing = match tokio::fs::read_dir(&place).await {
            Ok(listing) => listing,
            Err(error) => return Self::failed(format!("{}: {error}", place.display())),
        };
        let mut entries = Vec::new();
        let mut truncated = false;
        loop {
            let entry = match listing.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => break,
                Err(error) => return Self::failed(format!("{}: {error}", place.display())),
            };
            if entries.len() >= EnvLimit::Entries.value() {
                truncated = true;
                break;
            }
            let entry_path = entry.path();
            let metadata = match tokio::fs::symlink_metadata(&entry_path).await {
                Ok(metadata) => metadata,
                Err(error) => return Self::failed(format!("{}: {error}", entry_path.display())),
            };
            let kind = metadata.file_type();
            let kind = if kind.is_file() {
                "file"
            } else if kind.is_dir() {
                "dir"
            } else if kind.is_symlink() {
                "symlink"
            } else {
                "other"
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            entries.push(DirEntry::new(name, kind, metadata.len()));
        }
        entries.sort_by(|one, other| one.name().cmp(other.name()));
        EnvAnswer::ListDir { entries, truncated }
    }
}
