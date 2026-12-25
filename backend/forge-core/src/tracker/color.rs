//! The colours of labels.

use alloc::format;
use alloc::string::{String, ToString};

/// Which colour a label is drawn in.
pub struct LabelColor;

impl LabelColor {
    fn all() -> [&'static str; 8] {
        [
            "#d1453b", "#8b5cf6", "#2f7de1", "#c9861a", "#3a9a5b", "#d0508f", "#1c9aa6", "#6b7280",
        ]
    }

    /// A colour for a label made without one: the usual names get the usual
    /// colours, anything else one of the same eight, the same every time.
    #[must_use]
    pub fn of(name: &str) -> &'static str {
        let colors = Self::all();
        let lower = name.to_lowercase();
        let i = match lower.as_str() {
            "bug" | "defect" | "regression" | "broken" => 0,
            "feature" | "enhancement" | "improvement" => 1,
            "docs" | "documentation" => 2,
            "question" | "help" | "help wanted" => 3,
            "good first issue" | "easy" => 4,
            "security" => 5,
            "performance" | "speed" => 6,
            "chore" | "wontfix" | "duplicate" => 7,
            _ => {
                lower
                    .bytes()
                    .fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)))
                    as usize
                    % colors.len()
            }
        };
        colors[i]
    }

    /// The colour with its `#`, as labels of repositories and boards were
    /// kept without one. No colour stays none.
    #[must_use]
    pub fn hashed(color: &str) -> String {
        if color.is_empty() || color.starts_with('#') {
            color.to_string()
        } else {
            format!("#{color}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LabelColor;

    #[test]
    fn usual_names_have_usual_colours_and_the_rest_keep_theirs() {
        assert_eq!(LabelColor::of("Bug"), "#d1453b");
        assert_eq!(LabelColor::of("easy"), "#3a9a5b");
        // 7 * 31 + 'a' is 314, and 314 % 8 is 2.
        assert_eq!(LabelColor::of("a"), "#2f7de1");
        assert_eq!(LabelColor::of("garden"), LabelColor::of("Garden"));
    }

    #[test]
    fn a_colour_gets_its_hash_once() {
        assert_eq!(LabelColor::hashed("ee0701"), "#ee0701");
        assert_eq!(LabelColor::hashed("#ee0701"), "#ee0701");
        assert_eq!(LabelColor::hashed(""), "");
    }
}
