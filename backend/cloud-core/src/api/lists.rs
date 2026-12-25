//! How much the lists of the app's sidebar show.

/// The lists' lengths.
pub struct Lists;

impl Lists {
    /// How many of the last changed files are shown.
    #[must_use]
    pub const fn recent() -> usize {
        100
    }

    /// How many hits a search by name gives: what was asked, 1 to 200.
    #[must_use]
    pub fn search(asked: Option<&str>) -> usize {
        asked
            .and_then(|limit| limit.parse().ok())
            .unwrap_or(200)
            .clamp(1, 200)
    }

    /// How many pictures or films a list gives: 500 when not asked, never
    /// more than 5000.
    #[must_use]
    pub fn media(asked: Option<&str>) -> usize {
        asked
            .and_then(|limit| limit.parse().ok())
            .unwrap_or(500)
            .min(5000)
    }
}

/// The kinds of media a list is of.
pub struct Media;

impl Media {
    /// The content types' beginnings: one kind, or pictures and films.
    #[must_use]
    pub fn prefixes(kind: Option<&str>) -> &'static [&'static str] {
        match kind {
            Some("video") => &["video/"],
            Some("audio") => &["audio/"],
            Some("image") => &["image/"],
            _ => &["image/", "video/"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_never_longer_than_it_may_be() {
        assert_eq!(Lists::search(None), 200);
        assert_eq!(Lists::search(Some("0")), 1);
        assert_eq!(Lists::search(Some("900")), 200);
        assert_eq!(Lists::media(Some("x")), 500);
        assert_eq!(Lists::media(Some("0")), 0);
        assert_eq!(Lists::media(Some("9000")), 5000);
        assert_eq!(Media::prefixes(Some("odd")), ["image/", "video/"]);
    }
}
