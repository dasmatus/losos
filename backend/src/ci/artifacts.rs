//! Build outputs: what a job's `actions/upload-artifact` keeps.
//!
//! Each is one gzipped tar in `artifacts/<job>/<name>.tar.gz` on the box
//! that owns the run, whichever box built it. A later job gets them back
//! in its commit archive, under [`Bundle::dir`], for `download-artifact`.

pub use losos_ci_core::artifact::{Artifact, Limit};

use std::io::Write;
use std::path::{Path, PathBuf};

/// The artifacts of every job, in one directory.
#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    #[must_use]
    pub fn new(dir: &Path) -> Store {
        Store {
            dir: dir.join("artifacts"),
        }
    }

    fn job_dir(&self, job: i64) -> PathBuf {
        self.dir.join(job.to_string())
    }

    /// Where `name` of `job` is, if it is kept.
    #[must_use]
    pub fn path(&self, job: i64, name: &str) -> Option<PathBuf> {
        if !Artifact::valid_name(name) {
            return None;
        }
        let p = self.job_dir(job).join(Artifact::file(name));
        p.is_file().then_some(p)
    }

    /// Keep `data` as `name` of `job`. `taken` is every name the run
    /// already holds: GitHub refuses a second upload under one name.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn put(&self, job: i64, name: &str, data: &[u8], taken: &[Artifact]) -> anyhow::Result<()> {
        Artifact::admit(job, name, data.len(), taken).map_err(anyhow::Error::msg)?;
        let dir = self.job_dir(job);
        std::fs::create_dir_all(&dir)?;
        let tmp = dir.join(format!(".{name}.part"));
        std::fs::write(&tmp, data)?;
        std::fs::rename(&tmp, dir.join(Artifact::file(name)))?;
        Ok(())
    }

    /// The artifacts of `jobs`, by job and then name.
    #[must_use]
    pub fn list(&self, jobs: &[i64]) -> Vec<Artifact> {
        let mut out = Vec::new();
        for &job in jobs {
            let Ok(entries) = std::fs::read_dir(self.job_dir(job)) else {
                continue;
            };
            for e in entries.flatten() {
                let file = e.file_name().to_string_lossy().into_owned();
                if let Some(name) = Artifact::of_file(&file) {
                    let size = e.metadata().map_or(0, |m| m.len());
                    out.push(Artifact {
                        job,
                        name: name.into(),
                        size,
                    });
                }
            }
        }
        out.sort_by(|a, b| (a.job, &a.name).cmp(&(b.job, &b.name)));
        out
    }

    /// Forget a job's artifacts with its log.
    pub fn forget(&self, job: i64) {
        let _ = std::fs::remove_dir_all(self.job_dir(job));
    }
}

/// The run's artifacts, appended to a job's commit archive.
pub struct Bundle;

impl Bundle {
    /// Where they land in the job's archive; the runner moves them out.
    #[must_use]
    pub fn dir() -> &'static str {
        ".losos-artifacts"
    }

    /// `archive` with a second gzip member holding `artifacts`, as long as
    /// the whole stays within [`Limit::Bytes`]; what does not fit is named.
    pub fn append(store: &Store, archive: &[u8], artifacts: &[Artifact]) -> (Vec<u8>, Vec<String>) {
        let mut out = archive.to_vec();
        let mut left_out = Vec::new();
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
            Vec::new(),
            flate2::Compression::none(),
        ));
        let mut size = archive.len();
        for a in artifacts {
            let fits = usize::try_from(a.size).is_ok_and(|s| size + s + 1024 <= Limit::Bytes.get());
            let data = store
                .path(a.job, &a.name)
                .and_then(|p| std::fs::read(p).ok());
            match data.filter(|_| fits) {
                Some(data) => {
                    size += data.len() + 1024;
                    let mut h = tar::Header::new_gnu();
                    h.set_size(data.len() as u64);
                    h.set_mode(0o644);
                    h.set_cksum();
                    let path = format!("{}/{}", Bundle::dir(), Artifact::file(&a.name));
                    if tar.append_data(&mut h, path, data.as_slice()).is_err() {
                        left_out.push(a.name.clone());
                    }
                }
                None => left_out.push(a.name.clone()),
            }
        }
        if left_out.len() < artifacts.len() {
            if let Ok(member) = tar.into_inner().and_then(flate2::write::GzEncoder::finish) {
                let _ = out.write_all(&member);
            }
        }
        (out, left_out)
    }
}

#[cfg(test)]
mod tests;
