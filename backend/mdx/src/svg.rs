//! The inline SVG a `<Chart>` is drawn as (`figures/chart.rs`), as the
//! allowlist in `sanitize.rs` keeps it: these elements, their geometry
//! and nothing that names a URL, a script or a style. Every value is
//! numbers and a few fixed words.

/// What `sanitize` asks about SVG.
pub(crate) enum Svg {}

impl Svg {
    /// The SVG elements a page may carry.
    pub(crate) fn tags() -> [&'static str; 8] {
        [
            "svg", "g", "rect", "path", "circle", "line", "text", "title",
        ]
    }

    /// The attributes `tag` may carry besides `class`.
    pub(crate) fn attributes(tag: &str) -> &'static [&'static str] {
        match tag {
            "svg" => &["viewBox", "role", "aria-label"],
            "rect" => &["x", "y", "width", "height"],
            "path" => &["d", "pathLength"],
            "circle" => &[
                "cx",
                "cy",
                "r",
                "fill",
                "stroke-width",
                "pathLength",
                "stroke-dasharray",
                "stroke-dashoffset",
                "transform",
            ],
            "line" => &["x1", "y1", "x2", "y2"],
            "text" => &["x", "y", "text-anchor"],
            _ => &[],
        }
    }

    /// Whether `tag` is one of the SVG elements.
    pub(crate) fn has(tag: &str) -> bool {
        Self::tags().contains(&tag)
    }

    /// `value` if `attribute` may hold it.
    pub(crate) fn value(attribute: &str, value: &str) -> Option<String> {
        let ok = match attribute {
            "role" => value == "img",
            "aria-label" => value.len() <= 512,
            "fill" => value == "none",
            "text-anchor" => matches!(value, "start" | "middle" | "end"),
            "d" => Self::numbers(value, b"MLZ"),
            "transform" => value
                .strip_prefix("rotate(")
                .and_then(|v| v.strip_suffix(')'))
                .is_some_and(|v| Self::numbers(v, b"")),
            _ => Self::numbers(value, b""),
        };
        ok.then(|| value.to_string())
    }

    /// Numbers, spaces and the letters in `also`, at most 16 KiB.
    fn numbers(value: &str, also: &[u8]) -> bool {
        value.len() <= 16384
            && value
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b' ') || also.contains(&b))
    }
}
