//! Paying the seller out.

use super::{
    approve, check_destination, close_account, close_token_account, load_held, transfer,
    with_deposit_signer,
};
use pinocchio::error::{ProgramError, ProgramResult};
use pinocchio::{AccountView, Address};

/// Paying the seller out.
pub(super) struct Release;

impl Release {
    /// Fee to the treasury, the rest to the seller recorded in `pay`, when two
    /// of the three keys agree.
    pub(super) fn release(program_id: &Address, accounts: &mut [AccountView]) -> ProgramResult {
        let [authority, config, deposit, vault, seller_token, treasury_token, payer, mint, token, sysvar, ..] =
            accounts
        else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };
        let h = load_held(program_id, *config, *deposit, *vault, *payer, *mint, *token)?;
        approve(&h, deposit.address(), *authority, *sysvar, 0)?;
        check_destination(*seller_token, h.cfg.mint(), h.deposit.seller())?;
        check_destination(*treasury_token, h.cfg.mint(), h.cfg.treasury())?;
        let stray = h.balance - h.deposit.gross();
        let d = &h.deposit;
        with_deposit_signer(d, |signer| {
            transfer(
                *vault,
                *mint,
                *treasury_token,
                *deposit,
                d.fee() + stray,
                h.decimals,
                signer,
            )?;
            transfer(
                *vault,
                *mint,
                *seller_token,
                *deposit,
                d.gross() - d.fee(),
                h.decimals,
                signer,
            )?;
            close_token_account(*vault, *payer, *deposit, signer)
        })?;
        close_account(deposit, payer)
    }
}
