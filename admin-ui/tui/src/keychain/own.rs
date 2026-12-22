//! Where the `LosOS` app keeps a password of its own on each system.

use std::path::Path;
use std::sync::Arc;

use super::{unavailable, Attributes, Item, Keychain, SecretTool};

#[cfg(any(windows, target_os = "macos", target_os = "ios"))]
mod native;
mod private;

pub use private::PrivateFiles;

/// The app's own store.
pub struct Own;

impl Own {
    /// The system's store; on Android a file in `private`, a folder no other
    /// app can open.
    #[must_use]
    pub fn keychain(private: &Path) -> Arc<dyn Keychain + Send + Sync> {
        if cfg!(target_os = "android") {
            return Arc::new(PrivateFiles::new(private));
        }
        #[cfg(any(windows, target_os = "macos", target_os = "ios"))]
        return Arc::new(native::NativeKeychain);
        #[cfg(not(any(windows, target_os = "macos", target_os = "ios")))]
        Arc::new(SecretTool::new("secret-tool"))
    }
}
