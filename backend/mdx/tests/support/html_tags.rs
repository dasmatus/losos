//! The tags of rendered HTML, read back for the hostile-input tests.

/// A tag in the output: its name and its attributes, values unescaped.
pub(crate) struct Tag {
    pub(crate) name: String,
    pub(crate) attrs: Vec<(String, String)>,
}

/// The output's tags. render.rs and ammonia write every attribute as
/// `name="value"` with `"` escaped, so this is enough to read them back.
pub(crate) fn tags(html: &str) -> Vec<Tag> {
    let mut out = Vec::new();
    for chunk in html.split('<').skip(1) {
        if chunk.starts_with('/') {
            continue;
        }
        let inside = chunk.split('>').next().unwrap_or("");
        let name: String = inside
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let mut attrs = Vec::new();
        let mut rest = &inside[name.len()..];
        loop {
            rest = rest.trim_start();
            if rest.is_empty() {
                break;
            }
            let key: String = rest
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '=')
                .collect();
            rest = &rest[key.len()..];
            let mut value = String::new();
            if let Some(r) = rest.strip_prefix("=\"") {
                let end = r.find('"').expect("a closed attribute");
                value = r[..end]
                    .replace("&quot;", "\"")
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&");
                rest = &r[end + 1..];
            }
            if key.is_empty() {
                break;
            }
            attrs.push((key.to_ascii_lowercase(), value));
        }
        out.push(Tag {
            name: name.to_ascii_lowercase(),
            attrs,
        });
    }
    out
}
