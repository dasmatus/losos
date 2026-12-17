//! The harness's half for taps: top-ups, opening, closing and settling.

use super::*;

impl Edge {
    pub(crate) fn top_up_ix(&self, buyer: &Address, amount: u64, t: &TopUp) -> Instruction {
        let (balance, vault) = self.balance_of(buyer);
        let mut data = vec![ix::TOP_UP];
        data.extend_from_slice(&amount.to_le_bytes());
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new(*buyer, true),
                AccountMeta::new(ata(buyer), false),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new(t.balance.unwrap_or(balance), false),
                AccountMeta::new(t.vault.unwrap_or(vault), false),
                AccountMeta::new_readonly(t.mint.unwrap_or(self.mint), false),
                AccountMeta::new_readonly(t.token.unwrap_or(TOKEN), false),
                AccountMeta::new_readonly(SYSTEM, false),
            ],
            data,
        }
    }

    pub(crate) fn top_up_with(
        &mut self,
        buyer: &Keypair,
        amount: u64,
        t: &TopUp,
    ) -> Result<(), TransactionError> {
        let ix = self.top_up_ix(&buyer.pubkey(), amount, t);
        self.send(&[ix], &[buyer])
    }

    pub(crate) fn top_up(&mut self, buyer: &Keypair, amount: u64) -> Result<(), TransactionError> {
        self.top_up_with(buyer, amount, &TopUp::default())
    }

    pub(crate) fn open_tap_ix(&self, buyer: &Address, o: &Open) -> Instruction {
        let mut data = vec![ix::OPEN_TAP];
        data.extend_from_slice(&o.id);
        data.extend_from_slice(&o.rate.to_le_bytes());
        data.extend_from_slice(&o.fee_bps.to_le_bytes());
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new(*buyer, true),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new_readonly(o.balance.unwrap_or(self.balance_of(buyer).0), false),
                AccountMeta::new(o.tap.unwrap_or(self.tap_by(buyer, &o.id)), false),
                AccountMeta::new_readonly(o.seller.unwrap_or(self.seller.pubkey()), false),
                AccountMeta::new_readonly(SYSTEM, false),
            ],
            data,
        }
    }

    pub(crate) fn open_tap(&mut self, buyer: &Keypair, o: &Open) -> Result<(), TransactionError> {
        let ix = self.open_tap_ix(&buyer.pubkey(), o);
        self.send(&[ix], &[buyer])
    }

    /// The payer tops up `amount` and opens the standard tap `n` at `RATE`.
    pub(crate) fn tapped(&mut self, n: u8, amount: u64) -> [u8; 32] {
        let payer = self.payer();
        if amount > 0 {
            self.top_up(&payer, amount).unwrap();
        }
        let o = Open::new(n);
        self.open_tap(&payer, &o).unwrap();
        o.id
    }

    pub(crate) fn close_tap_ix(&self, by: &Address, id: &[u8; 32], buyer: Address) -> Instruction {
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new_readonly(*by, true),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new(self.tap_of(id), false),
                AccountMeta::new(buyer, false),
            ],
            data: vec![ix::CLOSE_TAP],
        }
    }

    pub(crate) fn close_tap(
        &mut self,
        by: &Keypair,
        id: &[u8; 32],
    ) -> Result<(), TransactionError> {
        let ix = self.close_tap_ix(&by.pubkey(), id, self.payer.pubkey());
        self.send(&[ix], &[by])
    }

    pub(crate) fn settle_tap_ix(
        &self,
        by: &Address,
        id: &[u8; 32],
        amount: u64,
        s: &SettleTo,
    ) -> Instruction {
        let buyer = s.buyer.unwrap_or(self.payer.pubkey());
        let (balance, vault) = self.balance_of(&s.balance_of.unwrap_or(buyer));
        let mut data = vec![ix::SETTLE_TAP];
        data.extend_from_slice(&amount.to_le_bytes());
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new_readonly(*by, true),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new(s.tap.unwrap_or(self.tap_by(&buyer, id)), false),
                AccountMeta::new_readonly(s.balance.unwrap_or(balance), false),
                AccountMeta::new(s.vault.unwrap_or(vault), false),
                AccountMeta::new(s.seller_token.unwrap_or(ata(&self.seller.pubkey())), false),
                AccountMeta::new(
                    s.treasury_token.unwrap_or(ata(&self.treasury.pubkey())),
                    false,
                ),
                AccountMeta::new(buyer, false),
                AccountMeta::new_readonly(s.mint.unwrap_or(self.mint), false),
                AccountMeta::new_readonly(s.token.unwrap_or(TOKEN), false),
            ],
            data,
        }
    }

    pub(crate) fn settle_tap_with(
        &mut self,
        by: &Keypair,
        id: &[u8; 32],
        amount: u64,
        s: &SettleTo,
    ) -> Result<(), TransactionError> {
        let ix = self.settle_tap_ix(&by.pubkey(), id, amount, s);
        self.send(&[ix], &[by])
    }

    pub(crate) fn settle_tap(
        &mut self,
        id: &[u8; 32],
        amount: u64,
    ) -> Result<(), TransactionError> {
        let releaser = self.releaser();
        self.settle_tap_with(&releaser, id, amount, &SettleTo::default())
    }
}
