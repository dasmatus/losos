//! A picture the tests store.

use super::*;

impl Profiles {
    /// Store a new picture of `kind` for `name`, made from `bytes` by
    /// [`normalize`].
    pub(crate) fn put_image(
        &self,
        name: &str,
        kind: Kind,
        bytes: &[u8],
    ) -> anyhow::Result<Profile> {
        Profiles::check_name(name)?;
        let picture = normalize(kind, bytes)?;
        self.put_normalized(name, kind, picture, || Ok(true))
    }
}
