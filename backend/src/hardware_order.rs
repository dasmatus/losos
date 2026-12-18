//! A hardware order from LosOS Diagrams, as lososd relays it to the official
//! edge: the cart, where it ships and the wallet that pays. The edge prices
//! the cart from its own catalogue and keeps the address; this only stops
//! nonsense leaving the box. Payment is a plain USDC transfer to the edge's
//! treasury, made by the page's wallet and then named to the edge.

use serde::{Deserialize, Serialize};

/// Bounds of an order, the same as the edge's.
#[derive(Debug, Clone, Copy)]
pub enum Limit {
    Lines,
    Quantity,
    Field,
}

impl Limit {
    #[must_use]
    pub fn value(self) -> usize {
        match self {
            Self::Lines => 8,
            Self::Quantity => 20,
            Self::Field => 120,
        }
    }
}

/// One line of the cart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub sku: String,
    pub quantity: u64,
}

impl Line {
    fn sku_ok(&self) -> bool {
        !self.sku.is_empty()
            && self.sku.len() <= 32
            && self
                .sku
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn quantity_ok(&self) -> bool {
        usize::try_from(self.quantity).is_ok_and(|q| (1..=Limit::Quantity.value()).contains(&q))
    }
}

/// Where the order ships.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shipping {
    pub name: String,
    pub street: String,
    pub city: String,
    pub postal: String,
    /// ISO 3166-1 alpha-2.
    pub country: String,
}

impl Shipping {
    fn line_ok(text: &str) -> bool {
        !text.trim().is_empty()
            && text.chars().count() <= Limit::Field.value()
            && !text.chars().any(char::is_control)
    }

    fn validate(&self) -> Result<(), &'static str> {
        if ![&self.name, &self.street, &self.city, &self.postal]
            .iter()
            .all(|line| Self::line_ok(line))
        {
            return Err("fill in every line of the shipping address");
        }
        if self.country.len() != 2 || !self.country.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err("country is not a two-letter country code");
        }
        Ok(())
    }
}

/// `POST /api/lab/order`'s body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HardwareOrder {
    pub items: Vec<Line>,
    pub ship: Shipping,
    /// The EVM address the payment will come from.
    pub from: String,
}

impl HardwareOrder {
    /// Why the order cannot go to the edge, if it cannot.
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.items.is_empty() || self.items.len() > Limit::Lines.value() {
            return Err("the order needs 1 to 8 lines");
        }
        if !self.items.iter().all(Line::sku_ok) {
            return Err("an item in the order is not valid");
        }
        if !self.items.iter().all(Line::quantity_ok) {
            return Err("a quantity is out of range (1 to 20)");
        }
        let hex = self.from.strip_prefix("0x").unwrap_or("");
        if hex.len() != 40 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("from is not an 0x address");
        }
        self.ship.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order() -> HardwareOrder {
        HardwareOrder {
            items: vec![Line {
                sku: "box".into(),
                quantity: 2,
            }],
            ship: Shipping {
                name: "Jana Novak".into(),
                street: "Hlavna 1".into(),
                city: "Bratislava".into(),
                postal: "81101".into(),
                country: "SK".into(),
            },
            from: format!("0x{}", "ab".repeat(20)),
        }
    }

    #[test]
    fn a_complete_order_passes_and_anything_odd_is_refused() {
        assert_eq!(order().validate(), Ok(()));
        let refused = |change: fn(&mut HardwareOrder)| {
            let mut o = order();
            change(&mut o);
            o.validate().is_err()
        };
        assert!(refused(|o| o.items.clear()));
        assert!(refused(|o| o.items[0].quantity = 0));
        assert!(refused(|o| o.items[0].quantity = 21));
        assert!(refused(|o| o.items[0].sku = "../x".into()));
        assert!(refused(|o| o.items = vec![o.items[0].clone(); 9]));
        assert!(refused(|o| o.from = "nope".into()));
        assert!(refused(|o| o.ship.street = " ".into()));
        assert!(refused(|o| o.ship.city = "a\nb".into()));
        assert!(refused(|o| o.ship.country = "sk".into()));
    }
}
