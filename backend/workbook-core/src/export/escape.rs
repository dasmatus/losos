//! Text and numbers as the exported files' XML holds them.

use alloc::format;
use alloc::string::String;

/// What goes into an XML file, escaped.
pub struct XmlEscape;

impl XmlEscape {
    /// The line every XML file starts with.
    #[must_use]
    pub fn declaration() -> &'static str {
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n"
    }

    /// Text for an element or an attribute, control characters left out.
    #[must_use]
    pub fn text(raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        for letter in raw.chars() {
            match letter {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                '\'' => out.push_str("&apos;"),
                letter
                    if (letter as u32) < 0x20
                        && letter != '\t'
                        && letter != '\n'
                        && letter != '\r' => {}
                letter => out.push(letter),
            }
        }
        out
    }

    /// A number as both formats write it, never with an exponent.
    #[must_use]
    pub fn number(value: f64) -> String {
        format!("{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::XmlEscape;

    #[test]
    fn markup_is_escaped_and_control_characters_dropped() {
        assert_eq!(
            XmlEscape::text("a<b & \"c\"\u{1}\n"),
            "a&lt;b &amp; &quot;c&quot;\n"
        );
        assert_eq!(XmlEscape::number(-5.0), "-5");
        assert_eq!(XmlEscape::number(0.5), "0.5");
    }
}
