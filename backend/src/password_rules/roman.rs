//! Roman numerals: every unbroken run of the upper-case letters.

pub(super) struct Roman;

impl Roman {
    fn value(letter: char) -> Option<u64> {
        Some(match letter {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => return None,
        })
    }

    pub(super) fn numerals(text: &str) -> impl Iterator<Item = &str> {
        text.split(|letter| Self::value(letter).is_none())
            .filter(|run| !run.is_empty())
    }

    /// A letter before a larger one counts against it, as in IX.
    fn read(numeral: &str) -> u64 {
        let mut total = 0;
        let mut largest = 0;
        for worth in numeral.chars().rev().filter_map(Self::value) {
            if worth < largest {
                total -= worth.min(total);
            } else {
                total += worth;
                largest = worth;
            }
        }
        total
    }

    /// Every numeral multiplied together, or `None` with none to multiply.
    pub(super) fn product(text: &str) -> Option<u64> {
        Self::numerals(text)
            .map(Self::read)
            .reduce(u64::saturating_mul)
    }
}
