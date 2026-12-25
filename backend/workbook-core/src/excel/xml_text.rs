//! Names and text of a workbook's XML, as its reader reports them.

use alloc::string::{String, ToString};

/// An XML name or a run of text, still as written.
pub struct XmlText;

impl XmlText {
    /// A name without its namespace prefix.
    #[must_use]
    pub fn local(name: &str) -> String {
        name.rsplit(':').next().unwrap_or(name).to_string()
    }

    /// Text with its entities put back.
    #[must_use]
    pub fn unescape(raw: &str) -> String {
        raw.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&#39;", "'")
            .replace("&amp;", "&")
    }

    /// The five XML entities and numeric character references, as quick-xml 0.42
    /// reports them in `Event::GeneralRef` rather than expanding them into text.
    #[must_use]
    pub fn entity(name: &str) -> Option<String> {
        match name {
            "amp" => Some("&".into()),
            "lt" => Some("<".into()),
            "gt" => Some(">".into()),
            "quot" => Some("\"".into()),
            "apos" => Some("'".into()),
            hex if hex.starts_with("#x") => u32::from_str_radix(&hex[2..], 16)
                .ok()
                .and_then(char::from_u32)
                .map(String::from),
            decimal if decimal.starts_with('#') => decimal[1..]
                .parse()
                .ok()
                .and_then(char::from_u32)
                .map(String::from),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::XmlText;

    #[test]
    fn entities_and_prefixes_are_resolved() {
        assert_eq!(XmlText::local("x:sheet"), "sheet");
        assert_eq!(XmlText::unescape("a &lt; b &amp;amp; c"), "a < b &amp; c");
        assert_eq!(XmlText::entity("#x17e").as_deref(), Some("ž"));
        assert_eq!(XmlText::entity("#382").as_deref(), Some("ž"));
        assert_eq!(XmlText::entity("bogus"), None);
    }
}
