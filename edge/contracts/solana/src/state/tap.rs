//! The bytes of a tap's account.

use super::{address, bytes, u64_le, Tap, TAP_TAG};
use crate::EscrowError;
use pinocchio::error::ProgramError;
use pinocchio::{AccountView, Address};

impl Tap {
    #[must_use]
    pub const fn len() -> usize {
        158
    }

    /// # Errors
    /// The account is not a tap of this program.
    pub fn load(program_id: &Address, account: &AccountView) -> Result<Self, ProgramError> {
        if !account.owned_by(program_id) {
            return Err(EscrowError::NoTap.into());
        }
        let data = account.try_borrow()?;
        Self::read(&data).ok_or(EscrowError::NoTap.into())
    }

    #[must_use]
    pub fn read(data: &[u8]) -> Option<Self> {
        if data.len() != Self::len() || data[0] != TAP_TAG || data[2] > 1 {
            return None;
        }
        Some(Self {
            bump: data[1],
            config: address(data, 4),
            buyer: address(data, 36),
            seller: address(data, 68),
            id: bytes(data, 100),
            rate: u64_le(data, 132),
            settled_at: u64_le(data, 140).cast_signed(),
            closed_at: (data[2] == 1).then(|| u64_le(data, 148).cast_signed()),
            fee_bps: u16::from_le_bytes([data[156], data[157]]),
        })
    }

    pub fn write(&self, data: &mut [u8]) {
        data[0] = TAP_TAG;
        data[1] = self.bump;
        data[2] = u8::from(self.closed_at.is_some());
        data[3] = 0;
        data[4..36].copy_from_slice(self.config.as_ref());
        data[36..68].copy_from_slice(self.buyer.as_ref());
        data[68..100].copy_from_slice(self.seller.as_ref());
        data[100..132].copy_from_slice(&self.id);
        data[132..140].copy_from_slice(&self.rate.to_le_bytes());
        data[140..148].copy_from_slice(&self.settled_at.to_le_bytes());
        data[148..156].copy_from_slice(&self.closed_at.unwrap_or(0).to_le_bytes());
        data[156..158].copy_from_slice(&self.fee_bps.to_le_bytes());
    }
}
