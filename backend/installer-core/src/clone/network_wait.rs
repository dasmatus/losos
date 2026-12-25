//! The wait for the flake's host to resolve, before the clone.

use alloc::format;
use alloc::string::String;
use core::time::Duration;

/// How the wait for one host is going.
///
/// The installer starts long before the network has a lease. Resolution is
/// the test because it needs a lease and a working resolver, exactly what is
/// missing until then.
#[derive(Debug, Clone)]
pub struct NetworkWait<'host> {
    host: &'host str,
    timeout: Duration,
    announced: bool,
}

impl<'host> NetworkWait<'host> {
    /// Wait for `host`, giving up after `timeout`.
    #[must_use]
    pub fn new(host: &'host str, timeout: Duration) -> Self {
        Self {
            host,
            timeout,
            announced: false,
        }
    }

    /// The time limit: `LOSOS_NETWORK_TIMEOUT` in seconds, else ten minutes.
    #[must_use]
    pub fn limit(setting: Option<&str>) -> Duration {
        Duration::from_secs(setting.and_then(|text| text.parse().ok()).unwrap_or(600))
    }

    /// The host resolves: the line that says so, if the wait was announced.
    #[must_use]
    pub fn resolved(&self) -> Option<String> {
        self.announced
            .then(|| format!("losos-install: network is up, {} resolves", self.host))
    }

    /// The host does not resolve after `waited`: the line to print, at first
    /// and then every half minute.
    ///
    /// # Errors
    /// The time is up, with what the person can do about it.
    pub fn unresolved(&mut self, waited: Duration) -> Result<Option<String>, String> {
        let host = self.host;
        if waited >= self.timeout {
            return Err(format!(
                "no network: {host} did not resolve within {}s. Plug in a network \
                 cable, or run nmtui to join Wi-Fi, then run losos-install again",
                self.timeout.as_secs()
            ));
        }
        if self.announced && waited.as_secs() % 30 >= 2 {
            return Ok(None);
        }
        self.announced = true;
        Ok(Some(format!(
            "losos-install: waiting for network ({host} does not resolve yet, {}s so far). \
             Plug in a cable; for Wi-Fi press Ctrl-C, run nmtui, then run losos-install",
            waited.as_secs()
        )))
    }
}

#[cfg(test)]
mod tests;
