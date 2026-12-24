//! Several changes that happen together or not at all.

use crate::{Connection, Result};
use std::ops::Deref;

/// When a transaction takes the right to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionBehavior {
    /// At its first change.
    Deferred,
    /// At once.
    Immediate,
}

/// An open transaction, undone when dropped.
pub struct Transaction<'conn> {
    connection: &'conn Connection,
    open: bool,
}

impl<'conn> Transaction<'conn> {
    pub(crate) fn begin(
        connection: &'conn Connection,
        behavior: TransactionBehavior,
    ) -> Result<Self> {
        connection.execute_batch(match behavior {
            TransactionBehavior::Deferred => "BEGIN",
            TransactionBehavior::Immediate => "BEGIN IMMEDIATE",
        })?;
        Ok(Self {
            connection,
            open: true,
        })
    }

    /// Keep the changes.
    ///
    /// # Errors
    /// The engine's; then nothing is kept.
    pub fn commit(mut self) -> Result<()> {
        self.connection.execute_batch("COMMIT")?;
        self.open = false;
        Ok(())
    }

    /// Undo the changes.
    ///
    /// # Errors
    /// The engine's.
    pub fn rollback(mut self) -> Result<()> {
        self.open = false;
        self.connection.execute_batch("ROLLBACK")
    }
}

impl Deref for Transaction<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.connection
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        if self.open {
            // The engine undoes it by itself when the statement fails.
            let _ = self.connection.execute_batch("ROLLBACK");
        }
    }
}
