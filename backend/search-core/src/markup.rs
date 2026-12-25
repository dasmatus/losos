//! The text of XML and HTML, without a parser that could refuse it.

use alloc::format;
use alloc::string::String;

/// A document's markup, read for its text.
pub struct Markup;

impl Markup {
    /// The text of an XML or HTML document: tags out, entities decoded, scripts
    /// and styles dropped.
    #[must_use]
    pub fn text(xml: &str) -> String {
        let mut out = String::with_capacity(xml.len() / 3);
        let mut rest = xml;
        while let Some(lt) = rest.find('<') {
            Self::decode_into(&mut out, &rest[..lt]);
            rest = &rest[lt..];
            if let Some(body) = rest.strip_prefix("<!--") {
                rest = body.find("-->").map_or("", |end| &body[end + 3..]);
                continue;
            }
            if let Some(body) = rest.strip_prefix("<![CDATA[") {
                let end = body.find("]]>").unwrap_or(body.len());
                out.push_str(&body[..end]);
                rest = body.get(end + 3..).unwrap_or("");
                continue;
            }
            let Some(gt) = rest.find('>') else {
                rest = "";
                break;
            };
            let tag = &rest[1..gt];
            rest = &rest[gt + 1..];
            let closing = tag.starts_with('/');
            let name = tag
                .trim_start_matches('/')
                .split(|letter: char| letter.is_whitespace() || letter == '/')
                .next()
                .unwrap_or("");
            let local = name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase();
            if !closing && (local == "script" || local == "style") {
                let close = format!("</{name}");
                rest = rest.find(&close).map_or("", |at| &rest[at..]);
                continue;
            }
            if Self::breaks().contains(&local.as_str()) && !out.ends_with(char::is_whitespace) {
                out.push(if local == "p" || local == "h" {
                    '\n'
                } else {
                    ' '
                });
            }
        }
        Self::decode_into(&mut out, rest);
        out
    }

    fn decode_into(out: &mut String, text: &str) {
        let mut rest = text;
        while let Some(amp) = rest.find('&') {
            out.push_str(&rest[..amp]);
            rest = &rest[amp..];
            let Some(semi) = rest.bytes().take(12).position(|byte| byte == b';') else {
                out.push('&');
                rest = &rest[1..];
                continue;
            };
            let entity = &rest[1..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                number => number
                    .strip_prefix("#x")
                    .or_else(|| number.strip_prefix("#X"))
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .or_else(|| {
                        number
                            .strip_prefix('#')
                            .and_then(|digits| digits.parse().ok())
                    })
                    .and_then(char::from_u32),
            };
            if let Some(letter) = decoded {
                out.push(letter);
                rest = &rest[semi + 1..];
            } else {
                out.push('&');
                rest = &rest[1..];
            }
        }
        out.push_str(rest);
    }

    /// Elements whose start or end separates words. Everything else (a Word
    /// run, a span) joins its text to its neighbour's, because documents split
    /// one word across several of those.
    fn breaks() -> &'static [&'static str] {
        &[
            "p",
            "h",
            "h1",
            "h2",
            "h3",
            "h4",
            "h5",
            "h6",
            "br",
            "tab",
            "s",
            "line-break",
            "tc",
            "td",
            "th",
            "tr",
            "li",
            "div",
            "si",
            "c",
            "table-cell",
            "list-item",
            "title",
            "section",
            "article",
            "header",
            "footer",
            "blockquote",
            "pre",
            "cr",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::Markup;
    use alloc::string::String;
    use alloc::vec::Vec;

    #[test]
    fn xml_loses_its_tags_but_keeps_words_whole() {
        let docx = r#"<w:document><w:body><w:p><w:r><w:t>Hel</w:t></w:r><w:r><w:t xml:space="preserve">lo &amp; tax</w:t></w:r></w:p><w:p><w:r><w:t>Second</w:t></w:r></w:p></w:body></w:document>"#;
        assert_eq!(Markup::text(docx).trim(), "Hello & tax\nSecond");
        let html = "<html><head><style>p{}</style><script>var x = 1 < 2;</script></head><body><p>Caf&#233; &lt;3</p><td>a</td><td>b</td></body></html>";
        assert_eq!(
            Markup::text(html).split_whitespace().collect::<Vec<_>>(),
            ["Café", "<3", "a", "b"]
        );
    }

    #[test]
    fn broken_entities_stay_as_written() {
        let mut out = String::new();
        Markup::decode_into(&mut out, "fish & chips &bogus; &#x41;");
        assert_eq!(out, "fish & chips &bogus; A");
    }
}
