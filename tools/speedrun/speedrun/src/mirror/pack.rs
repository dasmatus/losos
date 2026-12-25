//! An undeltified git pack, built in a temporary file and handed to
//! `git index-pack` at the end.

use std::fs;
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::error::Result;

use super::catfile::Kind;
use super::gitdir::GitDir;

pub(super) struct PackWriter {
    path: PathBuf,
    body: BufWriter<fs::File>,
    count: u32,
}

impl PackWriter {
    pub(super) fn new(git: &GitDir) -> Result<PackWriter> {
        let dir = git.value().join("objects/pack");
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("tmp_speedrun_{}.body", std::process::id()));
        let body = BufWriter::new(fs::File::create(&path)?);
        Ok(PackWriter {
            path,
            body,
            count: 0,
        })
    }

    /// One object: a type and size header, then the zlib bytes.
    pub(super) fn add(&mut self, kind: Kind, data: &[u8]) -> Result<()> {
        let mut size = data.len();
        let mut header = [0u8; 10];
        let low = u8::try_from(size & 0x0f).unwrap_or_default();
        header[0] = ((kind as u8) << 4) | low;
        size >>= 4;
        let mut used = 1;
        while size > 0 {
            header[used - 1] |= 0x80;
            header[used] = u8::try_from(size & 0x7f).unwrap_or_default();
            size >>= 7;
            used += 1;
        }
        self.body.write_all(&header[..used])?;
        self.body
            .write_all(&miniz_oxide::deflate::compress_to_vec_zlib(data, 1))?;
        self.count += 1;
        Ok(())
    }

    /// Index the pack; returns how many objects it held.
    pub(super) fn finish(mut self, git: &GitDir) -> Result<usize> {
        self.body.flush()?;
        if self.count > 0 {
            self.index(git, &self.path)?;
        }
        Ok(self.count as usize)
    }

    /// Stream header, body and checksum into `git index-pack`.
    fn index(&self, git: &GitDir, body: &Path) -> Result<()> {
        let mut child = git
            .command()
            .args(["index-pack", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| GitDir::missing(&e))?;
        {
            let mut input = BufWriter::new(child.stdin.take().expect("piped stdin"));
            let mut sha = sha1_smol::Sha1::new();
            let mut header = [0u8; 12];
            header[..4].copy_from_slice(b"PACK");
            header[4..8].copy_from_slice(&2u32.to_be_bytes());
            header[8..].copy_from_slice(&self.count.to_be_bytes());
            sha.update(&header);
            input.write_all(&header)?;
            let mut file = fs::File::open(body)?;
            let mut buf = vec![0u8; 1 << 16];
            loop {
                let n = file.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                sha.update(&buf[..n]);
                input.write_all(&buf[..n])?;
            }
            input.write_all(&sha.digest().bytes())?;
            input.flush()?;
        }
        let out = child.wait_with_output()?;
        if !out.status.success() {
            return Err(GitDir::refused("index-pack", &out));
        }
        Ok(())
    }
}

impl Drop for PackWriter {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
