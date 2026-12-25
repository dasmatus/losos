//! The Windows shares, on for the tests.

use super::*;

impl People {
    /// Turn the Windows shares on, with all they write under `dir`.
    pub(crate) fn share_with_windows(&mut self, dir: &std::path::Path) {
        let under = |name: &str| dir.join(name);
        self.windows = Some(crate::windows::Windows::new(
            under("windows"),
            under("userdb"),
            under("cloud"),
            None,
        ));
    }
}
