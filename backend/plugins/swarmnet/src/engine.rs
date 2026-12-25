//! An account's Docker, asked over its socket.

use crate::account::Account;
use crate::network::Network;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_plugin::http;
use serde_json::Value;

/// One account's daemon.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(account), new)]
pub struct Engine(Account);

impl Engine {
    fn get(self, path: &str) -> Result<Value, String> {
        let answer = http::Request::get(&format!("{}{path}", self.0.socket()))
            .timeout_ms(10_000)
            .fetch(4 << 20)
            .map_err(|error| error.to_string())?;
        if !answer.is_success() {
            return Err(format!("Docker answered {}", answer.status));
        }
        answer
            .json()
            .ok_or_else(|| "Docker's answer is not JSON".to_string())
    }

    /// The overlay networks this daemon takes part in.
    ///
    /// # Errors
    /// The daemon does not run or does not answer.
    pub fn networks(self) -> Result<Vec<Network>, String> {
        // filters={"driver":["overlay"]}
        let listed = self.get("/networks?filters=%7B%22driver%22%3A%5B%22overlay%22%5D%7D")?;
        let ids = listed
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|network| network["Id"].as_str());
        // A network removed since it was listed is left out.
        Ok(ids
            .filter_map(|id| self.get(&format!("/networks/{id}")).ok())
            .map(|seen| Network::parse(&seen))
            .collect())
    }
}
