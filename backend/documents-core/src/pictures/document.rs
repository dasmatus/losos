//! Everyone's picture settings, beside the Binance orders that are waiting
//! to finish: `pictures.json` as it is on disk.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::{Limit, Mark, Settings};

/// Who started an order, and when.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    name: String,
    at: u64,
}

/// What Binance's word on an order did to the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing, so there is nothing to write.
    Unchanged,
    /// The order is forgotten and nobody was marked.
    Closed,
    /// The order is forgotten and this person is now an adult.
    Marked(String),
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Document {
    #[serde(default)]
    people: BTreeMap<String, Settings>,
    /// Binance orders waiting to finish, by order ID, with the person who
    /// started each.
    #[serde(default)]
    orders: BTreeMap<String, Order>,
}

impl Document {
    /// `name`'s settings, or the defaults.
    #[must_use]
    pub fn settings(&self, name: &str) -> Settings {
        self.people.get(name).cloned().unwrap_or_default()
    }

    /// Keep `settings` for `name`. Settings that are the defaults take no
    /// entry.
    pub fn keep(&mut self, name: &str, settings: Settings) {
        if settings == Settings::default() {
            self.people.remove(name);
        } else {
            self.people.insert(name.to_owned(), settings);
        }
    }

    /// Everyone's age mark, for People.
    #[must_use]
    pub fn marks(self) -> BTreeMap<String, Mark> {
        self.people
            .into_iter()
            .filter_map(|(name, settings)| settings.age().map(|mark| (name, mark)))
            .collect()
    }

    /// Note that `name` started the Binance order `order_id`. Orders too old
    /// to finish go, and the oldest go when there are too many.
    pub fn order_started(&mut self, name: &str, order_id: &str, now: u64) {
        self.orders
            .retain(|_, order| now.saturating_sub(order.at) < Limit::OrderAge.seconds());
        while self.orders.len() >= Limit::Orders.size() {
            let Some(oldest) = self
                .orders
                .iter()
                .min_by_key(|(_, order)| order.at)
                .map(|(id, _)| id.clone())
            else {
                break;
            };
            self.orders.remove(&oldest);
        }
        let order = Order {
            name: name.to_owned(),
            at: now,
        };
        self.orders.insert(order_id.to_owned(), order);
    }

    /// Binance said where `order_id` is. A finished purchase (`done`: the
    /// coins left Binance, `kept`: they stayed in the buyer's account) marks
    /// whoever started it as an adult, unless an administrator marked them
    /// as a child. A finished or failed order is then forgotten.
    pub fn order_stage(&mut self, order_id: &str, stage: &str, now: u64) -> Outcome {
        let finished = matches!(stage, "done" | "kept");
        if !finished && stage != "failed" {
            return Outcome::Unchanged;
        }
        let Some(order) = self.orders.remove(order_id) else {
            return Outcome::Unchanged;
        };
        if finished
            && self
                .people
                .entry(order.name.clone())
                .or_default()
                .bought(now)
        {
            Outcome::Marked(order.name)
        } else {
            Outcome::Closed
        }
    }

    /// Forget everything about `name`. Says whether there was anything.
    pub fn forget(&mut self, name: &str) -> bool {
        let before = self.orders.len();
        self.orders.retain(|_, order| order.name != name);
        self.people.remove(name).is_some() || self.orders.len() != before
    }
}
