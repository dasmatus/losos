//! Rules ready to be copied, each a file in `examples/`. The later ones are
//! rules of The Password Game by Neal Agarwal (neal.fun/password-game).

use alloc::{
    format,
    string::{String, ToString},
};

use crate::text::Quoted;

/// A rule with a sentence and, where it has one, a number to put in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Example {
    Longer,
    NoName,
    NoCommon,
    NoYear,
    DigitSum,
    Month,
    Roman,
    Sponsor,
    RomanProduct,
    Element,
    Moon,
    LeapYear,
    Egg,
    ElementSum,
    Lifter,
    Affirmation,
    Caterpillars,
    OwnLength,
    Prime,
}

impl Example {
    /// Every example with its id and body, in the order they are shown.
    fn all() -> [(Example, &'static str, &'static str); 19] {
        [
            (
                Self::Longer,
                "longer",
                include_str!("../examples/longer.rhai"),
            ),
            (
                Self::NoName,
                "no-name",
                include_str!("../examples/no-name.rhai"),
            ),
            (
                Self::NoCommon,
                "no-common",
                include_str!("../examples/no-common.rhai"),
            ),
            (
                Self::NoYear,
                "no-year",
                include_str!("../examples/no-year.rhai"),
            ),
            (
                Self::DigitSum,
                "digits-25",
                include_str!("../examples/digit-sum.rhai"),
            ),
            (Self::Month, "month", include_str!("../examples/month.rhai")),
            (Self::Roman, "roman", include_str!("../examples/roman.rhai")),
            (
                Self::Sponsor,
                "sponsor",
                include_str!("../examples/sponsor.rhai"),
            ),
            (
                Self::RomanProduct,
                "roman-35",
                include_str!("../examples/roman-product.rhai"),
            ),
            (
                Self::Element,
                "element",
                include_str!("../examples/element.rhai"),
            ),
            (Self::Moon, "moon", include_str!("../examples/moon.rhai")),
            (
                Self::LeapYear,
                "leap-year",
                include_str!("../examples/leap-year.rhai"),
            ),
            (Self::Egg, "egg", include_str!("../examples/egg.rhai")),
            (
                Self::ElementSum,
                "atoms-200",
                include_str!("../examples/element-sum.rhai"),
            ),
            (
                Self::Lifter,
                "lifter",
                include_str!("../examples/lifter.rhai"),
            ),
            (
                Self::Affirmation,
                "affirmation",
                include_str!("../examples/affirmation.rhai"),
            ),
            (
                Self::Caterpillars,
                "caterpillars",
                include_str!("../examples/caterpillars.rhai"),
            ),
            (
                Self::OwnLength,
                "own-length",
                include_str!("../examples/own-length.rhai"),
            ),
            (Self::Prime, "prime", include_str!("../examples/prime.rhai")),
        ]
    }

    #[must_use]
    pub fn named(id: &str) -> Option<Example> {
        Self::all()
            .into_iter()
            .find_map(|(example, known, _)| (known == id).then_some(example))
    }

    pub fn ids() -> impl Iterator<Item = &'static str> {
        Self::all().into_iter().map(|(_, id, _)| id)
    }

    fn body(self) -> &'static str {
        Self::all()
            .into_iter()
            .find_map(|(example, _, body)| (example == self).then_some(body))
            .unwrap_or_default()
    }

    /// The example's own number, for those that have one.
    fn number(self) -> u32 {
        match self {
            Self::Longer => 16,
            Self::DigitSum => 25,
            Self::RomanProduct => 35,
            Self::ElementSum => 200,
            _ => 0,
        }
    }

    /// The whole rule under a sentence in the reader's language.
    #[must_use]
    pub fn script(self, says: &str) -> String {
        self.with(says, self.number())
    }

    pub(crate) fn with(self, says: &str, number: u32) -> String {
        let body = self
            .body()
            .trim_end()
            .replace("NUMBER", &number.to_string());
        format!("rule {} {{\n{body}\n}}\n", Quoted::text(says))
    }
}
