//! One occurrence of a repeat left out.

use super::line::Line;
use super::time::Time;
use alloc::string::String;
use alloc::vec::Vec;

impl Time {
    /// The object `old` with the occurrence at this time left out of its
    /// repeat (`EXDATE`).
    /// # Errors
    /// When the object has no event.
    pub fn exclude_from(&self, old: &str) -> Result<String, String> {
        let lines = Line::unfold(old);
        let mut out = Vec::with_capacity(lines.len() + 1);
        let mut depth = 0usize;
        let mut main = false;
        let mut done = false;
        for line in lines {
            let parsed = Line::parse(&line);
            match parsed.name().as_str() {
                "BEGIN" => {
                    depth += 1;
                    if depth == 2 {
                        main = parsed.says("VEVENT");
                    }
                }
                "RECURRENCE-ID" if depth == 2 => main = false,
                "END" => {
                    if depth == 2 && main && !done {
                        out.push(self.property("EXDATE"));
                        done = true;
                    }
                    depth = depth.saturating_sub(1);
                }
                _ => {}
            }
            out.push(line);
        }
        if !done {
            return Err("the object has no event".into());
        }
        Ok(Line::join(&out))
    }
}
