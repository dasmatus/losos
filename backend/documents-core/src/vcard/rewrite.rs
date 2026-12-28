//! One card written over the one a phone or a desktop app stored.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use super::line::Line;
use super::text::Text;
use super::unfold::Unfold;
use super::{Out, Version};

impl Version {
    /// The version a stored card is written in: 4.0 when it says so, 3.0
    /// for everything else (2.1 is not kept as it was).
    #[must_use]
    pub fn of(text: &str) -> Version {
        let four = Unfold::lines(text)
            .iter()
            .any(|line| line.trim().eq_ignore_ascii_case("VERSION:4.0"));
        if four {
            Version::V4
        } else {
            Version::V3
        }
    }
}

impl Out<'_> {
    /// This card over `original`: what is read there is written anew, every
    /// other line stays as it was, so what the page has no field for
    /// survives. `keep_photo` keeps the old `PHOTO` in place of this one's.
    /// Quoted-printable lines, which 3.0 and 4.0 forbid, are dropped.
    #[must_use]
    pub fn rewrite(&self, original: &str, version: Version, keep_photo: bool) -> String {
        let lines = Self::first_card(original);
        let anew = |line: &Line| line.is_read() && !(keep_photo && *line.name() == "PHOTO");
        // An Apple X-ABLabel goes with the line its group labelled.
        let labelled: BTreeSet<&str> = lines
            .iter()
            .filter(|(_, line)| !line.group().is_empty() && anew(line))
            .map(|(_, line)| line.group().as_str())
            .collect();
        let mut extra = String::new();
        for (raw, line) in &lines {
            let drop = anew(line)
                || (*line.name() == "X-ABLABEL" && labelled.contains(line.group().as_str()))
                || line.is_quoted_printable();
            if !drop {
                Text::new(raw).fold(&mut extra);
            }
        }
        let photo = self.photo().filter(|_| !keep_photo);
        let fresh = (*self).with_photo(photo);
        let mut card = Out::write(core::slice::from_ref(&fresh), version);
        let end = card.len() - "END:VCARD\r\n".len();
        card.insert_str(end, &extra);
        card
    }

    /// The lines of a file's first card, as written and as read.
    fn first_card(original: &str) -> Vec<(String, Line)> {
        let mut lines = Vec::new();
        let mut depth = 0usize;
        for raw in Unfold::lines(original.strip_prefix('\u{feff}').unwrap_or(original)) {
            let Some(line) = Line::read(&raw) else {
                continue;
            };
            if line.frames("BEGIN") {
                depth += 1;
            } else if line.frames("END") {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    break;
                }
            } else if depth == 1 {
                lines.push((raw, line));
            }
        }
        lines
    }
}
