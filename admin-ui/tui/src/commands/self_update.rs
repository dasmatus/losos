//! `losos self-update`, as the command line asks for it.

use super::Io;
use crate::problem::Result;
use crate::self_update::{Options, Update};

impl Io {
    pub(super) fn self_update(
        &mut self,
        check: bool,
        tag: Option<String>,
        force: bool,
    ) -> Result<u8> {
        let options = Options::build().check(check).tag(tag).force(force).done();
        Update::run(self, &options)
    }
}
