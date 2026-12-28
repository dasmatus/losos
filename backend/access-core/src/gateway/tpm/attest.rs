//! What a quote vouches for, `TPMS_ATTEST`.

use alloc::vec::Vec;

use super::reader::Reader;
use super::{Tag, TpmError};

/// A `TPMS_ATTEST` of a quote: what the TPM vouched for.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(extra_data, reset_count, selection, pcr_digest), build)]
pub struct Attest {
    /// The caller's qualifying data, echoed: a box puts its nonce here.
    extra_data: Vec<u8>,
    /// Boots since the TPM was made, and restarts since this boot.
    reset_count: u32,
    restart_count: u32,
    /// The PCRs quoted, per bank: `(hash, indices)`.
    selection: Vec<(u16, Vec<u8>)>,
    /// The hash of the quoted PCR values, concatenated in index order.
    pcr_digest: Vec<u8>,
}

impl Attest {
    /// Read a `TPMS_ATTEST`.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn parse(bytes: &[u8]) -> Result<Attest, TpmError> {
        let mut reader = Reader::new(bytes);
        if reader.u32()? != Tag::Generated.word() {
            return Err(TpmError::Malformed("not made by a TPM"));
        }
        if reader.u16()? != Tag::attest_quote() {
            return Err(TpmError::Malformed("not a quote"));
        }
        let _signer = reader.sized()?;
        let extra_data = reader.sized()?.to_vec();
        let _clock = reader.u64()?;
        let reset_count = reader.u32()?;
        let restart_count = reader.u32()?;
        let _safe = reader.u8()?;
        let _firmware = reader.u64()?;
        let selection = Self::read_selection(&mut reader)?;
        let pcr_digest = reader.sized()?.to_vec();
        reader.done()?;
        Ok(Attest {
            extra_data,
            reset_count,
            restart_count,
            selection,
            pcr_digest,
        })
    }

    fn read_selection(reader: &mut Reader<'_>) -> Result<Vec<(u16, Vec<u8>)>, TpmError> {
        let count = reader.u32()?;
        if count > 4 {
            return Err(TpmError::Malformed("too many PCR banks"));
        }
        let mut selection = Vec::new();
        for _ in 0..count {
            let hash = reader.u16()?;
            let size = reader.u8()?;
            let bitmap = reader.take(usize::from(size))?;
            let mut indices = Vec::new();
            for (byte, bits) in bitmap.iter().enumerate() {
                for bit in 0..8u8 {
                    if bits & (1 << bit) != 0 {
                        indices.push(u8::try_from(byte * 8).unwrap_or(u8::MAX) + bit);
                    }
                }
            }
            selection.push((hash, indices));
        }
        Ok(selection)
    }
}
