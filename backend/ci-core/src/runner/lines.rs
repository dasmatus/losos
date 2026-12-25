//! A log that arrives in pieces, as whole lines.

use alloc::string::String;

/// The line that has not ended yet.
#[derive(Debug, Default)]
pub struct Lines {
    open: String,
}

impl Lines {
    /// Hand `out` every line `text` ends, without its line break.
    pub fn push(&mut self, text: &str, out: &mut dyn FnMut(&str)) {
        self.open.push_str(text);
        while let Some(end) = self.open.find('\n') {
            let line: String = self.open.drain(..=end).collect();
            out(line.trim_end_matches(['\n', '\r']));
        }
    }

    /// Hand `out` what is left of a log that ended without a line break.
    pub fn flush(&mut self, out: &mut dyn FnMut(&str)) {
        if !self.open.is_empty() {
            out(&core::mem::take(&mut self.open));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Lines;
    use alloc::string::ToString;
    use alloc::vec::Vec;

    #[test]
    fn pieces_become_lines() {
        let mut lines = Lines::default();
        let mut got = Vec::new();
        let mut out = |line: &str| got.push(line.to_string());
        lines.push("on", &mut out);
        lines.push("e\r\n\ntwo\nthr", &mut out);
        lines.flush(&mut out);
        lines.flush(&mut out);
        assert_eq!(got, ["one", "", "two", "thr"]);
    }
}
