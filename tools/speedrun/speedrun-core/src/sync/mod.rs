//! What to send: reachability, ancestry and transfer plans over a
//! [`crate::store::Store`].
//!
//! Files: `reach` walks what a commit or tree reaches, `history`
//! answers ancestry, `plan` decides what a receiver lacks.

use crate::prelude::*;
mod history;
mod plan;
mod reach;

pub use history::*;
pub use plan::*;
pub use reach::*;

use crate::error::{Error, Result};
use crate::hash::ObjectId;
use crate::store::{Shallow, Store};

/// A shallow read that treats a missing object as an error.
pub(crate) trait ShallowObjects: Store {
    fn shallow_object(&mut self, id: &ObjectId) -> Result<Shallow> {
        self.get_shallow(id)?.ok_or(Error::Missing(*id))
    }
}

impl<S: Store + ?Sized> ShallowObjects for S {}
