//! Folded lines put back together, looking at every byte once.

use alloc::string::String;
use alloc::vec::Vec;

#[cfg(test)]
#[path = "tests/unfold.rs"]
mod tests;

/// One logical line while its pieces are still being added.
#[derive(Default)]
pub(super) struct Unfold {
    text: String,
    /// How much of `text` has been searched for the colon.
    searched: usize,
    /// Whether the colon that ends the parameters was found.
    head_ended: bool,
    /// Whether the parameters say quoted-printable.
    quoted_printable: bool,
}

impl Unfold {
    /// Lines with folding undone: a line that starts with a space or a tab
    /// continues the one before, and a quoted-printable line that ends in
    /// `=` continues on the next.
    pub(super) fn lines(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut last: Option<Unfold> = None;
        let mut soft = false;
        for line in text.split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let folded = line.strip_prefix([' ', '\t']);
            match (&mut last, folded) {
                (Some(last), _) if soft => last.add(line),
                (Some(last), Some(more)) => last.add(more),
                _ if line.trim().is_empty() => {
                    soft = false;
                    continue;
                }
                _ => {
                    let mut next = Unfold::default();
                    next.add(line);
                    out.extend(last.replace(next).map(|done| done.text));
                }
            }
            soft = last.as_mut().is_some_and(Unfold::soft_break);
        }
        out.extend(last.map(|done| done.text));
        out
    }

    /// Adds a piece, and reads on in the parameters if they go on in it.
    fn add(&mut self, piece: &str) {
        self.text.push_str(piece);
        if self.head_ended {
            return;
        }
        let bytes = self.text.as_bytes();
        let colon = bytes[self.searched..].iter().position(|&byte| byte == b':');
        let end = colon.map_or(bytes.len(), |at| self.searched + at);
        // The words may have begun in the piece before.
        let wanted = b"QUOTED-PRINTABLE";
        let start = self.searched.saturating_sub(wanted.len());
        self.quoted_printable |= bytes[start..end]
            .windows(wanted.len())
            .any(|window| window.eq_ignore_ascii_case(wanted));
        self.head_ended = colon.is_some();
        self.searched = end;
    }

    /// Takes off a quoted-printable line's closing `=`, if it has one.
    fn soft_break(&mut self) -> bool {
        let soft = self.quoted_printable && self.text.ends_with('=');
        if soft {
            self.text.pop();
            self.searched = self.searched.min(self.text.len());
        }
        soft
    }
}
