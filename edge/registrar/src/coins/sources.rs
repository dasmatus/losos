//! Where the prices of coins come from.

use super::{parse_micros, Coin, PriceError, PriceSource, PRICE_TIMEOUT};
use serde_json::Value;

impl PriceSource {
    pub(super) fn url(&self, coin: Coin) -> String {
        match self {
            PriceSource::Kraken { base } => format!(
                "{}/0/public/Ticker?pair={}",
                base.trim_end_matches('/'),
                coin.kraken_pair()
            ),
            PriceSource::CoinGecko { base } => {
                let id = coin.gecko_id();
                format!(
                    "{}/api/v3/simple/price?ids={id}&vs_currencies=usd",
                    base.trim_end_matches('/')
                )
            }
        }
    }

    /// The price in micro-dollars per whole coin from this source's reply.
    pub fn read(&self, coin: Coin, reply: &Value) -> Option<u128> {
        let text = match self {
            // {"error":[],"result":{"XXBTZUSD":{"c":["67123.40000","0.01"],…}}}
            // The result key is Kraken's own pair name, so take the only one.
            PriceSource::Kraken { .. } => {
                if reply
                    .get("error")
                    .and_then(Value::as_array)
                    .is_some_and(|e| !e.is_empty())
                {
                    return None;
                }
                let result = reply.get("result")?.as_object()?;
                if result.len() != 1 {
                    return None;
                }
                let pair = result.values().next()?;
                pair.get("c")?.get(0)?.as_str()?.to_string()
            }
            // {"bitcoin":{"usd":67123.4}}
            PriceSource::CoinGecko { .. } => match reply.get(coin.gecko_id())?.get("usd")? {
                Value::Number(n) => n.to_string(),
                Value::String(s) => s.clone(),
                _ => return None,
            },
        };
        parse_micros(&text).filter(|&p| p > 0)
    }

    pub(crate) async fn fetch(&self, coin: Coin) -> Result<u128, PriceError> {
        let client = reqwest::Client::builder()
            .timeout(PRICE_TIMEOUT)
            .build()
            .map_err(|_| PriceError::Unreachable(self.name()))?;
        let reply: Value = client
            .get(self.url(coin))
            .header("accept", "application/json")
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| PriceError::Unreachable(self.name()))?
            .json()
            .await
            .map_err(|_| PriceError::Unreadable(self.name()))?;
        self.read(coin, &reply)
            .ok_or(PriceError::Unreadable(self.name()))
    }
}
