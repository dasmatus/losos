//! Unpacking the members of an `.xlsx` within the import's budget.

pub(super) use losos_workbook_core::excel::budget::Budget;
use std::io::Read;

/// A budget that members are unpacked against.
pub(super) trait Unpack {
    /// Unpacks one member, stopping at the bound whatever its header claims.
    fn unpack(&mut self, member: impl Read) -> Result<Vec<u8>, String>;
}

impl Unpack for Budget {
    fn unpack(&mut self, member: impl Read) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        member
            .take(self.most_unpacked() + 1)
            .read_to_end(&mut out)
            .map_err(|e| e.to_string())?;
        self.charge_unpacked(out.len() as u64)?;
        Ok(out)
    }
}
