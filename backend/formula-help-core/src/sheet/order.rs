//! Whether values and operators take turns in a formula.

use super::{Shape, Token};

/// What has to come next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    Value,
    /// An operator, a comma or a closing bracket.
    Operator,
}

impl Order {
    /// The first token that stands where it cannot.
    pub(super) fn misplaced<'a, 'b>(tokens: &'b [Token<'a>]) -> Option<&'b Token<'a>> {
        let mut next = Order::Value;
        let mut last = None;
        for token in tokens {
            let Some(after) = next.after(*token, last) else {
                return Some(token);
            };
            next = after;
            last = Some(*token);
        }
        None
    }

    /// What has to come after a token, or nothing where it cannot stand.
    fn after(self, token: Token<'_>, last: Option<Token<'_>>) -> Option<Order> {
        let calls = |last: Token<'_>| last.shape() == Shape::Name;
        let opened = |last: Token<'_>| last.shape() == Shape::Open;
        match (self, token.shape()) {
            (Order::Value, Shape::Operator) if matches!(token.text(), "+" | "-") => {
                Some(Order::Value)
            }
            (Order::Value, Shape::Name) if token.is_word(&["NOT"]) => Some(Order::Value),
            (Order::Value, Shape::Close) if last.is_some_and(opened) => Some(Order::Operator),
            (Order::Value, Shape::Open)
            | (Order::Operator, Shape::Operator | Shape::Comma | Shape::Colon) => {
                Some(Order::Value)
            }
            (Order::Value, _) => token.ends_value().then_some(Order::Operator),
            (Order::Operator, Shape::Open) if last.is_some_and(calls) => Some(Order::Value),
            (Order::Operator, Shape::Name) if token.is_word(&["AND", "OR"]) => Some(Order::Value),
            (Order::Operator, Shape::Close) => Some(Order::Operator),
            (Order::Operator, _) => None,
        }
    }
}
