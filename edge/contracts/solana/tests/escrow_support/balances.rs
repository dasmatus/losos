//! The harness's half for balances: whose they are, asks and withdrawals.

use super::*;

impl Edge {
    pub(crate) fn balance_of(&self, buyer: &Address) -> (Address, Address) {
        let balance = Address::find_program_address(
            &[BALANCE_SEED, self.config.as_ref(), buyer.as_ref()],
            &self.program,
        )
        .0;
        let vault = Address::find_program_address(&[VAULT_SEED, balance.as_ref()], &self.program).0;
        (balance, vault)
    }

    /// The payer's tap `id`.
    pub(crate) fn tap_of(&self, id: &[u8; 32]) -> Address {
        self.tap_by(&self.payer.pubkey(), id)
    }

    pub(crate) fn tap_by(&self, buyer: &Address, id: &[u8; 32]) -> Address {
        Address::find_program_address(
            &[TAP_SEED, self.config.as_ref(), buyer.as_ref(), id],
            &self.program,
        )
        .0
    }

    /// Another buyer, with SOL and 100 USDC of its own.
    pub(crate) fn buyer(&mut self) -> Keypair {
        let k = Keypair::new();
        self.svm.airdrop(&k.pubkey(), 10_000_000_000).unwrap();
        self.token_account(&k.pubkey(), 100_000_000);
        k
    }

    pub(crate) fn stranger(&mut self) -> Keypair {
        let k = Keypair::new();
        self.svm.airdrop(&k.pubkey(), 1_000_000_000).unwrap();
        k
    }

    pub(crate) fn ask_ix(
        &self,
        buyer: &Address,
        amount: u64,
        balance: Option<Address>,
    ) -> Instruction {
        let mut data = vec![ix::ASK_WITHDRAWAL];
        data.extend_from_slice(&amount.to_le_bytes());
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new_readonly(*buyer, true),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new(balance.unwrap_or(self.balance_of(buyer).0), false),
            ],
            data,
        }
    }

    pub(crate) fn ask(&mut self, buyer: &Keypair, amount: u64) -> Result<(), TransactionError> {
        let ix = self.ask_ix(&buyer.pubkey(), amount, None);
        self.send(&[ix], &[buyer])
    }

    pub(crate) fn withdraw_ix(&self, buyer: &Address, w: &Out) -> Instruction {
        let (balance, vault) = self.balance_of(&w.balance_of.unwrap_or(*buyer));
        Instruction {
            program_id: self.program,
            accounts: vec![
                AccountMeta::new_readonly(*buyer, true),
                AccountMeta::new_readonly(self.config, false),
                AccountMeta::new(balance, false),
                AccountMeta::new(w.vault.unwrap_or(vault), false),
                AccountMeta::new(w.buyer_token.unwrap_or(ata(buyer)), false),
                AccountMeta::new_readonly(self.mint, false),
                AccountMeta::new_readonly(TOKEN, false),
            ],
            data: vec![ix::WITHDRAW],
        }
    }

    pub(crate) fn withdraw_with(
        &mut self,
        buyer: &Keypair,
        w: &Out,
    ) -> Result<(), TransactionError> {
        let ix = self.withdraw_ix(&buyer.pubkey(), w);
        self.send(&[ix], &[buyer])
    }

    pub(crate) fn withdraw(&mut self, buyer: &Keypair) -> Result<(), TransactionError> {
        self.withdraw_with(buyer, &Out::default())
    }

    pub(crate) fn tap(&self, id: &[u8; 32]) -> Option<Tap> {
        self.tap_for(&self.payer.pubkey(), id)
    }

    pub(crate) fn tap_for(&self, buyer: &Address, id: &[u8; 32]) -> Option<Tap> {
        self.svm
            .get_account(&self.tap_by(buyer, id))
            .filter(|a| a.owner == self.program && !a.data.is_empty())
            .and_then(|a| Tap::read(&a.data))
    }

    pub(crate) fn balance_account(&self, buyer: &Address) -> Option<Balance> {
        self.svm
            .get_account(&self.balance_of(buyer).0)
            .filter(|a| a.owner == self.program)
            .and_then(|a| Balance::read(&a.data))
    }

    /// What the buyer has prepaid: the vault's tokens.
    pub(crate) fn prepaid(&self, buyer: &Address) -> u64 {
        self.balance(&self.balance_of(buyer).1)
    }

    /// A mint that is not the config's, and a token account of it.
    pub(crate) fn lookalike(&mut self, owner: &Address) -> (Address, Address) {
        let mint = Address::new_unique();
        let rent = self.svm.minimum_balance_for_rent_exemption(82);
        self.svm
            .set_account(mint, account(rent, mint_data(6), TOKEN))
            .unwrap();
        let theirs = Address::new_unique();
        let rent = self.svm.minimum_balance_for_rent_exemption(165);
        self.svm
            .set_account(theirs, account(rent, token_data(&mint, owner, 0), TOKEN))
            .unwrap();
        (mint, theirs)
    }
}
