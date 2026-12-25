//! Whether a row meets a query's condition.

use super::{HttpDate, Like, Row, Value};
use crate::xml::{Element, Name, Namespace};
use alloc::string::ToString;
use core::cmp::Ordering;

/// Holds rows against conditions.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Matcher {
    http_date: HttpDate,
}

impl Matcher {
    /// The property an element names.
    pub(super) fn property(element: &Element) -> Option<Name> {
        element
            .child(Namespace::Dav.uri(), "prop")?
            .children()
            .first()
            .map(|child| child.name().clone())
    }

    /// Does `row` match the condition?
    #[must_use]
    pub fn matches(self, row: &Row<'_>, condition: &Element) -> bool {
        let (Some(Namespace::Dav), operator) = condition.name().known() else {
            return false;
        };
        let mut inner = condition.children().iter();
        match operator {
            "and" => inner.all(|child| self.matches(row, child)),
            "or" => inner.any(|child| self.matches(row, child)),
            "not" => !inner.all(|child| self.matches(row, child)),
            "is-collection" => row.dir(),
            "eq" | "like" | "gt" | "gte" | "lt" | "lte" => {
                self.compare(row, condition, operator).unwrap_or(false)
            }
            _ => false,
        }
    }

    /// One comparison; `None` when there is nothing to compare.
    fn compare(self, row: &Row<'_>, condition: &Element, operator: &str) -> Option<bool> {
        let name = Self::property(condition)?;
        let literal = condition
            .child(Namespace::Dav.uri(), "literal")
            .map(Element::deep_text)?;
        let value = row.value(&name)?;
        if operator == "like" {
            return Some(match &value {
                Value::Text(text) => Like::matches(&literal, text),
                Value::Num(number) => Like::matches(&literal, &number.to_string()),
            });
        }
        let order = match (&value, &Value::literal(&name, &literal, self.http_date)) {
            (Value::Num(left), Value::Num(right)) => left.partial_cmp(right),
            (Value::Text(left), Value::Text(right)) => {
                Some(left.to_lowercase().cmp(&right.to_lowercase()))
            }
            _ => None,
        }?;
        Some(match operator {
            "eq" => order == Ordering::Equal,
            "gt" => order.is_gt(),
            "gte" => order.is_ge(),
            "lt" => order.is_lt(),
            _ => order.is_le(),
        })
    }
}
