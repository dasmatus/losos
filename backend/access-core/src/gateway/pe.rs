//! Authenticode hashes of PE images: the digest UEFI firmware measures into
//! PCR 4 for every program it starts, after Microsoft's "Windows Authenticode
//! Portable Executable Signature Format" as EDK2's `HashPeImage` does it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use sha2::{Digest, Sha256};

/// Why the image does not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PeError {
    #[error("not a PE image: {0}")]
    Malformed(&'static str),
}

/// One section header, as much of it as hashing and extraction need.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name))]
pub struct Section {
    name: String,
    virtual_size: usize,
    raw_offset: usize,
    raw_size: usize,
}

struct Layout {
    checksum: usize,
    cert_entry: usize,
    cert: (usize, usize),
    headers: usize,
    sections: Vec<Section>,
}

/// A PE image's bytes.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct PeImage<'a>(&'a [u8]);

impl<'a> PeImage<'a> {
    fn array<const N: usize>(self, at: usize) -> Result<[u8; N], PeError> {
        self.0
            .get(at..at + N)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or(PeError::Malformed("truncated"))
    }

    fn u16_at(self, at: usize) -> Result<u16, PeError> {
        self.array(at).map(u16::from_le_bytes)
    }

    /// The `u32` at `at`, as the size or offset it is.
    fn size_at(self, at: usize) -> Result<usize, PeError> {
        self.array(at)
            .map(|bytes| u32::from_le_bytes(bytes) as usize)
    }

    fn layout(self) -> Result<Layout, PeError> {
        let pe = self.0;
        if pe.get(..2) != Some(b"MZ") {
            return Err(PeError::Malformed("no MZ header"));
        }
        let nt = self.size_at(0x3c)?;
        if pe.get(nt..nt + 4) != Some(b"PE\0\0") {
            return Err(PeError::Malformed("no PE signature"));
        }
        let coff = nt + 4;
        let count = usize::from(self.u16_at(coff + 2)?);
        let optional_size = usize::from(self.u16_at(coff + 16)?);
        let opt = coff + 20;
        let (dirs, rva_count_at) = match self.u16_at(opt)? {
            0x10b => (opt + 96, opt + 92),
            0x20b => (opt + 112, opt + 108),
            _ => {
                return Err(PeError::Malformed(
                    "an optional header that is neither PE32 nor PE32+",
                ))
            }
        };
        let headers = self.size_at(opt + 60)?;
        let cert_entry = dirs + 4 * 8;
        let cert = if self.size_at(rva_count_at)? > 4 {
            (self.size_at(cert_entry)?, self.size_at(cert_entry + 4)?)
        } else {
            (0, 0)
        };
        let table = opt + optional_size;
        let sections = (0..count)
            .map(|index| self.section_header(table + index * 40))
            .collect::<Result<_, _>>()?;
        if headers > pe.len() || cert_entry + 8 > headers {
            return Err(PeError::Malformed("headers past the end of the file"));
        }
        Ok(Layout {
            checksum: opt + 64,
            cert_entry,
            cert,
            headers,
            sections,
        })
    }

    fn section_header(self, at: usize) -> Result<Section, PeError> {
        let raw_name = self.array::<8>(at)?;
        let end = raw_name.iter().position(|b| *b == 0).unwrap_or(8);
        Ok(Section {
            name: String::from_utf8_lossy(&raw_name[..end]).to_string(),
            virtual_size: self.size_at(at + 8)?,
            raw_size: self.size_at(at + 16)?,
            raw_offset: self.size_at(at + 20)?,
        })
    }

    /// Its sections, in header order.
    ///
    /// # Errors
    /// Why the image does not read.
    pub fn sections(self) -> Result<Vec<Section>, PeError> {
        Ok(self.layout()?.sections)
    }

    /// The contents of the section called `name`, cut to its virtual size:
    /// the bytes a loader sees, and systemd-stub hands the firmware.
    ///
    /// # Errors
    /// Why the image does not read.
    pub fn section(self, name: &str) -> Result<Option<&'a [u8]>, PeError> {
        let Some(found) = self.layout()?.sections.into_iter().find(|s| s.name == name) else {
            return Ok(None);
        };
        let len = found.virtual_size.min(found.raw_size);
        self.0
            .get(found.raw_offset..found.raw_offset + len)
            .map(Some)
            .ok_or(PeError::Malformed("a section past the end of the file"))
    }

    /// Its Authenticode SHA-256: everything but the checksum, the
    /// certificate-table entry and the certificate table.
    ///
    /// # Errors
    /// Why the image does not read.
    pub fn authenticode_sha256(self) -> Result<[u8; 32], PeError> {
        let pe = self.0;
        let layout = self.layout()?;
        let mut hash = Sha256::new();
        hash.update(&pe[..layout.checksum]);
        hash.update(&pe[layout.checksum + 4..layout.cert_entry]);
        hash.update(&pe[layout.cert_entry + 8..layout.headers]);
        let mut sections: Vec<&Section> =
            layout.sections.iter().filter(|s| s.raw_size > 0).collect();
        sections.sort_by_key(|s| s.raw_offset);
        let mut hashed = layout.headers;
        for section in sections {
            let data = pe
                .get(section.raw_offset..section.raw_offset + section.raw_size)
                .ok_or(PeError::Malformed("a section past the end of the file"))?;
            hash.update(data);
            hashed += section.raw_size;
        }
        let (cert_at, cert_len) = layout.cert;
        let end = if cert_len > 0 && cert_at + cert_len <= pe.len() {
            pe.len() - cert_len
        } else {
            pe.len()
        };
        if end > hashed {
            hash.update(&pe[hashed..end]);
        }
        Ok(hash.finalize().into())
    }
}

#[cfg(test)]
pub(crate) mod tests;
