//! The two pictures a profile has.

/// Which of the two pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Square, shown round.
    Picture,
    /// Three times as wide as it is tall, behind the picture.
    Banner,
}

impl Kind {
    #[must_use]
    pub fn parse(said: &str) -> Option<Kind> {
        match said {
            "picture" => Some(Kind::Picture),
            "banner" => Some(Kind::Banner),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Picture => "picture",
            Kind::Banner => "banner",
        }
    }

    /// The size every stored picture of this kind has, at most: a smaller
    /// upload is cropped to the shape and kept at its own size.
    #[must_use]
    pub fn size(self) -> (u32, u32) {
        match self {
            Kind::Picture => (512, 512),
            Kind::Banner => (1500, 500),
        }
    }
}
