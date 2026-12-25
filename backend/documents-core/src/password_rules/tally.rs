//! Counting: characters, digits, years and primes.

/// A password being counted.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Tally<'a>(&'a str);

impl Tally<'_> {
    pub(super) fn characters(&self) -> u32 {
        self.count(|_| true)
    }

    pub(super) fn count(&self, wanted: impl Fn(char) -> bool) -> u32 {
        let found = self.0.chars().filter(|letter| wanted(*letter)).count();
        u32::try_from(found).unwrap_or(u32::MAX)
    }

    pub(super) fn digit_sum(&self) -> u32 {
        self.0
            .chars()
            .filter_map(|letter| letter.to_digit(10))
            .sum()
    }

    /// Any four digits in a row, from the year 1000 on.
    pub(super) fn has_leap_year(&self) -> bool {
        self.0.as_bytes().windows(4).any(|four| {
            four.iter().all(u8::is_ascii_digit)
                && Self::leap(
                    four.iter()
                        .fold(0, |year, digit| year * 10 + u32::from(digit - b'0')),
                )
        })
    }

    fn leap(year: u32) -> bool {
        year >= 1000
            && year.is_multiple_of(4)
            && (!year.is_multiple_of(100) || year.is_multiple_of(400))
    }

    pub(super) fn has_prime_length(&self) -> bool {
        let length = self.characters();
        length >= 2
            && (2..length)
                .take_while(|by| by * by <= length)
                .all(|by| !length.is_multiple_of(by))
    }
}
