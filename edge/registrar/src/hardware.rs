//! Hardware the edge's operator sells: boxes and gateways, ordered from the
//! `LosOS` Lab of a box that has `losos.lab.ordering.enable`.
//!
//! Unlike the market this is not a trade between tenants: the platform
//! sells its own goods. The catalogue is one JSON file the operator writes;
//! the registrar shows it and checks a cart against it, so every price is
//! one the operator set.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::market::SUPPORTED_CURRENCIES;

/// Most of one item in one order.
pub const MAX_QUANTITY: u64 = 20;
/// Most lines in one order; the catalogue is small.
pub const MAX_LINES: usize = 8;
/// Most items a catalogue may hold.
const MAX_ITEMS: usize = 16;
/// Highest unit price, in minor units: 10 000.00.
const MAX_UNIT_AMOUNT: u64 = 1_000_000;
/// The smallest price an item may have: 0.50.
const MIN_UNIT_AMOUNT: u64 = 50;
const MAX_NAME: usize = 80;
const MAX_DETAIL: usize = 200;
/// Shipping countries, ISO 3166-1 alpha-2.
const MAX_COUNTRIES: usize = 64;

/// One thing for sale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// `box` and `gateway` are what the Lab counts in a setup.
    sku: String,
    name: String,
    #[serde(default)]
    detail: String,
    /// Minor units of the catalogue's currency.
    unit_amount: u64,
}

/// What the edge sells, in which currency, shipped where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(currency, countries), take(currency))]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    currency: String,
    countries: Vec<String>,
    items: Vec<Item>,
}

/// One line of a cart, as a box sends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    sku: String,
    quantity: u64,
}

/// A cart line with the catalogue's own name and price.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Priced<'a> {
    item: &'a Item,
    quantity: u64,
}

fn sku_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn text_ok(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(char::is_control)
}

impl Catalogue {
    /// Read and check a catalogue file's contents.
    ///
    /// # Errors
    /// A sentence naming the first thing wrong with it.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let c: Self = serde_json::from_slice(bytes).map_err(|e| format!("not a catalogue: {e}"))?;
        c.check()?;
        Ok(c)
    }

    fn check(&self) -> Result<(), String> {
        if !SUPPORTED_CURRENCIES.contains(&self.currency.as_str()) {
            return Err(format!("unsupported currency {:?}", self.currency));
        }
        if self.countries.is_empty() || self.countries.len() > MAX_COUNTRIES {
            return Err("countries must name 1 to 64 shipping countries".to_string());
        }
        if let Some(bad) = self
            .countries
            .iter()
            .find(|c| c.len() != 2 || !c.bytes().all(|b| b.is_ascii_uppercase()))
        {
            return Err(format!("{bad:?} is not an ISO 3166-1 alpha-2 country code"));
        }
        if self.items.is_empty() || self.items.len() > MAX_ITEMS {
            return Err("items must hold 1 to 16 entries".to_string());
        }
        let mut seen = BTreeSet::new();
        for item in &self.items {
            if !sku_ok(&item.sku) {
                return Err(format!("bad sku {:?}", item.sku));
            }
            if !seen.insert(item.sku.as_str()) {
                return Err(format!("sku {:?} appears twice", item.sku));
            }
            if item.name.trim().is_empty() || !text_ok(&item.name, MAX_NAME) {
                return Err(format!("bad name for {:?}", item.sku));
            }
            if !text_ok(&item.detail, MAX_DETAIL) {
                return Err(format!("bad detail for {:?}", item.sku));
            }
            if !(MIN_UNIT_AMOUNT..=MAX_UNIT_AMOUNT).contains(&item.unit_amount) {
                return Err(format!("unit_amount of {:?} is out of range", item.sku));
            }
        }
        Ok(())
    }

    /// Read the catalogue at `path`.
    ///
    /// # Errors
    /// If it cannot be read or is not a valid catalogue.
    pub fn load(path: &str) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        Self::parse(&bytes).map_err(|e| format!("{path}: {e}"))
    }

    /// Price a cart against this catalogue: every sku known, each at most
    /// once, every quantity in range.
    ///
    /// # Errors
    /// A sentence safe to show the buyer.
    pub fn price<'a>(&'a self, lines: &[Line]) -> Result<Vec<Priced<'a>>, &'static str> {
        if lines.is_empty() {
            return Err("the order is empty");
        }
        if lines.len() > MAX_LINES {
            return Err("too many lines in one order");
        }
        let mut seen = BTreeSet::new();
        let mut out = Vec::with_capacity(lines.len());
        for line in lines {
            if !seen.insert(line.sku.as_str()) {
                return Err("an item appears twice in the order");
            }
            let item = self
                .items
                .iter()
                .find(|i| i.sku == line.sku)
                .ok_or("an item in the order is not sold here")?;
            if line.quantity == 0 || line.quantity > MAX_QUANTITY {
                return Err("a quantity is out of range (1 to 20)");
            }
            out.push(Priced {
                item,
                quantity: line.quantity,
            });
        }
        Ok(out)
    }
}

/// The total of a priced cart, in minor units. Cannot overflow: at most
/// [`MAX_LINES`] × [`MAX_QUANTITY`] × [`MAX_UNIT_AMOUNT`].
#[must_use]
pub fn total(lines: &[Priced<'_>]) -> u64 {
    lines.iter().map(|l| l.item.unit_amount * l.quantity).sum()
}

#[cfg(test)]
mod tests;
