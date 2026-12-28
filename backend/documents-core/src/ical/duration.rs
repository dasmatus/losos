//! Durations: `P1DT2H`, `-PT15M` and the like.

use alloc::string::String;

pub(super) struct Duration;

impl Duration {
    /// The duration in seconds, negative with a leading minus.
    pub(super) fn seconds(value: &str) -> Option<i64> {
        let value = value.trim();
        let (sign, value) = match value.strip_prefix('-') {
            Some(rest) => (-1, rest),
            None => (1, value.strip_prefix('+').unwrap_or(value)),
        };
        let value = value.strip_prefix('P')?;
        let mut total = 0i64;
        let mut number = String::new();
        let mut in_time = false;
        for letter in value.chars() {
            match letter {
                'T' => in_time = true,
                '0'..='9' => number.push(letter),
                unit => {
                    let amount: i64 = number.parse().ok()?;
                    number.clear();
                    let each = match (unit, in_time) {
                        ('W', _) => 7 * 86_400,
                        ('D', _) => 86_400,
                        ('H', true) => 3600,
                        ('M', true) => 60,
                        ('S', true) => 1,
                        _ => return None,
                    };
                    total = total.checked_add(amount.checked_mul(each)?)?;
                }
            }
        }
        number.is_empty().then_some(sign * total)
    }
}
