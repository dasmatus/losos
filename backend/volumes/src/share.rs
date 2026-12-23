//! How many of the box's disks each account may have connected at once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::Context as _;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Every account's share of the box's NBD devices.
#[derive(Default)]
pub struct Shares(Mutex<HashMap<String, Arc<Semaphore>>>);

/// `modules/volumes.nix` makes 64 devices, for four accounts.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Limit {
    Mounted = 16,
}

impl Shares {
    /// One disk of `account`'s share, until what is returned is dropped.
    ///
    /// # Errors
    /// The account has its whole share in use.
    pub fn take(&self, account: &str) -> anyhow::Result<OwnedSemaphorePermit> {
        let most = Limit::Mounted as usize;
        let mut shares = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let share = shares.entry(account.to_string());
        let share = share.or_insert_with(|| Arc::new(Semaphore::new(most)));
        let taken = share.clone().try_acquire_owned().ok();
        taken.with_context(|| format!("{account} has {most} volumes mounted here, the most it may"))
    }
}

#[cfg(test)]
mod tests {
    use super::Shares;

    #[test]
    fn one_account_never_takes_anothers_disks() {
        let shares = Shares::default();
        let mut held: Vec<_> = (0..16).map(|_| shares.take("mesh").expect("its")).collect();
        let refused = shares.take("mesh").expect_err("more than its share");
        assert!(refused.to_string().contains("16 volumes"), "{refused}");
        held.push(shares.take("notshared").expect("the owner's own share"));
        drop(held.remove(0));
        held.push(shares.take("mesh").expect("one was given back"));
    }
}
