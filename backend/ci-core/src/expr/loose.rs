//! GitHub's loose typing: what a JSON value is as a boolean, a number or a
//! text, and how two values compare.

use alloc::format;
use alloc::string::{String, ToString};
use serde_json::{Number, Value};

/// The conversions and comparisons between values of any type.
pub struct Loose;

impl Loose {
    /// GitHub's truthiness.
    #[must_use]
    pub fn truthy(value: &Value) -> bool {
        match value {
            Value::Null => false,
            Value::Bool(flag) => *flag,
            Value::Number(number) => number
                .as_f64()
                .is_some_and(|num| num != 0.0 && !num.is_nan()),
            Value::String(text) => !text.is_empty(),
            Value::Array(_) | Value::Object(_) => true,
        }
    }

    /// How a value reads when it lands in a string: `${{ }}` in text.
    #[must_use]
    pub fn to_text(value: &Value) -> String {
        match value {
            Value::Null => String::new(),
            Value::Bool(flag) => flag.to_string(),
            Value::Number(number) => number
                .as_f64()
                .and_then(Self::whole)
                .map_or_else(|| number.to_string(), |int| int.to_string()),
            Value::String(text) => text.clone(),
            other => serde_json::to_string_pretty(other).unwrap_or_default(),
        }
    }

    pub(super) fn to_number(value: &Value) -> f64 {
        match value {
            Value::Null => 0.0,
            Value::Bool(flag) => f64::from(u8::from(*flag)),
            Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
            Value::String(text) => Self::parse_number(text).unwrap_or(f64::NAN),
            Value::Array(_) | Value::Object(_) => f64::NAN,
        }
    }

    /// A number as a value: an integer when it is a whole one.
    pub(super) fn number(num: f64) -> Value {
        Self::whole(num).map_or_else(
            || Number::from_f64(num).map_or(Value::Null, Value::Number),
            Value::from,
        )
    }

    /// `num` as an integer, when it is a whole number an `f64` holds exactly.
    pub(super) fn whole(num: f64) -> Option<i64> {
        if num % 1.0 == 0.0 && num.abs() < 9.0e15 {
            format!("{num:.0}").parse().ok()
        } else {
            None
        }
    }

    /// A number as GitHub writes one: decimal, `0x` or `0o`. Empty is 0.
    pub(super) fn parse_number(text: &str) -> Option<f64> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Some(0.0);
        }
        let (negative, body) = match trimmed.strip_prefix('-') {
            Some(body) => (true, body),
            None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
        };
        let hex = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X"));
        let size = if let Some(hex) = hex {
            Self::radix(hex, 16)?
        } else if let Some(octal) = body.strip_prefix("0o") {
            Self::radix(octal, 8)?
        } else if body == "Infinity" {
            f64::INFINITY
        } else {
            if body
                .chars()
                .any(|ch| ch.is_alphabetic() && ch != 'e' && ch != 'E')
            {
                return None;
            }
            body.parse::<f64>().ok()?
        };
        Some(if negative { -size } else { size })
    }

    fn radix(digits: &str, radix: u32) -> Option<f64> {
        i64::from_str_radix(digits, radix)
            .ok()?
            .to_string()
            .parse()
            .ok()
    }

    pub(super) fn loose_eq(left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::String(one), Value::String(two)) => one.to_lowercase() == two.to_lowercase(),
            (Value::Null, Value::Null) => true,
            (Value::Array(_) | Value::Object(_), _) | (_, Value::Array(_) | Value::Object(_)) => {
                false
            }
            _ => Self::to_number(left) == Self::to_number(right),
        }
    }

    /// `<`, `<=`, `>` or `>=`: texts without case, everything else as numbers.
    pub(super) fn compare(op: &str, left: &Value, right: &Value) -> bool {
        if let (Value::String(one), Value::String(two)) = (left, right) {
            return Self::ordered(op, &one.to_lowercase(), &two.to_lowercase());
        }
        Self::ordered(op, &Self::to_number(left), &Self::to_number(right))
    }

    fn ordered<Side: PartialOrd>(op: &str, left: &Side, right: &Side) -> bool {
        match op {
            "<" => left < right,
            "<=" => left <= right,
            ">" => left > right,
            _ => left >= right,
        }
    }
}
