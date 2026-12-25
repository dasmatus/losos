//! Packing and unpacking xz.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::Command;
use std::process::Stdio;

/// Packing and unpacking xz.
pub(crate) struct Xz;

impl Xz {
    pub(crate) fn xz_compress(data: &[u8], max_in: usize, max_out: u64) -> Result<Vec<u8>, String> {
        if data.len() > max_in {
            return Err("workbook is too large to export".to_string());
        }
        let mut file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        file.write_all(data).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        let out = Command::new("xz")
            .arg("--compress")
            .arg("--stdout")
            .arg("--threads=1")
            .arg(file.path())
            .output()
            .map_err(|e| format!("xz is unavailable: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "xz failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        if out.stdout.len() as u64 > max_out {
            return Err("compressed workbook is too large".to_string());
        }
        Ok(out.stdout)
    }

    pub(crate) fn xz_decompress_bytes(data: &[u8], cap: usize) -> Result<Vec<u8>, String> {
        let mut file = tempfile::NamedTempFile::new().map_err(|e| e.to_string())?;
        file.write_all(data).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        Self::xz_decompress(file.path(), cap)
    }

    pub(crate) fn xz_decompress(path: &Path, cap: usize) -> Result<Vec<u8>, String> {
        let mut child = Command::new("xz")
            .arg("--decompress")
            .arg("--stdout")
            .arg(path)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("xz is unavailable: {e}"))?;
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| "xz has no output".to_string())?;
        loop {
            let n = stdout.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            if out.len() + n > cap {
                let _ = child.kill();
                let _ = child.wait();
                return Err("archive expands past the size cap".to_string());
            }
            out.extend_from_slice(&buf[..n]);
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("xz could not read the archive".to_string());
        }
        Ok(out)
    }
}
