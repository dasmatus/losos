//! A chunked upload's pieces: joined into one file, or swept when abandoned.

use super::{dav_error, store_error, Ctx, Uploads, BATCH, UPLOAD_TTL};
use crate::cloud::Cloud;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;
use std::io::Write;

pub struct Chunks;

impl Chunks {
    pub(super) fn chunk_names(dir: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| e.file_name().to_str().map(str::to_owned))
                    .filter(|n| !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) async fn assemble(
        ctx: &Ctx<'_>,
        owner: &str,
        dir: &std::path::Path,
        total: Option<u64>,
    ) -> Result<(tempfile::NamedTempFile, String), Box<HttpResponse>> {
        let mut names = Chunks::chunk_names(dir);
        Uploads::chunk_order(&mut names);
        let temp = ctx
            .cloud
            .store
            .temp_file(owner)
            .map_err(|e| store_error(&e))?;
        // Gigabytes for a large file: off the worker, in batches.
        let dir = dir.to_path_buf();
        let joined = actix_web::rt::task::spawn_blocking(move || {
            let mut temp = temp;
            let mut sha = ring::digest::Context::new(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY);
            let mut n: u64 = 0;
            let mut buf = vec![0u8; BATCH];
            for name in &names {
                let mut f = std::fs::File::open(dir.join(name))?;
                loop {
                    use std::io::Read;
                    let k = f.read(&mut buf)?;
                    if k == 0 {
                        break;
                    }
                    sha.update(&buf[..k]);
                    temp.write_all(&buf[..k])?;
                    n += k as u64;
                }
            }
            temp.flush()?;
            Ok::<_, std::io::Error>((temp, sha.finish(), n))
        })
        .await
        .map_err(std::io::Error::other)
        .and_then(|r| r);
        let (temp, sha, n) = joined.map_err(|e| store_error(&e.into()))?;
        if let Some(total) = total {
            if total != n {
                return Err(Box::new(dav_error(
                    StatusCode::BAD_REQUEST,
                    "Sabre\\DAV\\Exception\\BadRequest",
                    &format!("the chunks hold {n} bytes, not {total}"),
                )));
            }
        }
        Ok((temp, crate::cloud::util::hex(sha.as_ref())))
    }

    /// Remove upload transfers nobody finished.
    pub fn sweep_uploads(cloud: &Cloud) {
        let Ok(owners) = cloud.store.owners() else {
            return;
        };
        for owner in owners {
            let Ok(dir) = cloud.store.uploads_dir(&owner) else {
                continue;
            };
            let Ok(rd) = std::fs::read_dir(&dir) else {
                continue;
            };
            for e in rd.flatten() {
                let old = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|m| m.elapsed().ok())
                    .is_some_and(|age| age > UPLOAD_TTL);
                if old {
                    let p = e.path();
                    let _ = if p.is_dir() {
                        std::fs::remove_dir_all(&p)
                    } else {
                        std::fs::remove_file(&p)
                    };
                }
            }
        }
    }
}
