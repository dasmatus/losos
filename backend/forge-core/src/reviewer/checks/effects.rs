//! React effects that run after every render.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Kind, Lead, Line, Piece};

/// The check for an effect without its dependency list.
pub(super) struct Effects;

impl Effects {
    /// A React effect with no dependency list runs after every render; if it
    /// sets state, it renders again, forever.
    pub(super) fn check(piece: &Piece, head: Option<&str>) -> Vec<Lead> {
        let lines = Self::lines(piece, head);
        let mut out = Vec::new();
        for (start, line) in lines.iter().enumerate() {
            let Some(at) = ["useEffect(", "useLayoutEffect("]
                .iter()
                .find_map(|k| line.text().find(k).map(|p| p + k.len()))
            else {
                continue;
            };
            let Some((end, seen)) = Self::call(&lines, start, at) else {
                continue;
            };
            // At the call's own level the function has no comma of its own
            // (its parameters and body are deeper), so a comma there is the
            // second argument: the dependency list.
            let has_list = seen.contains(',');
            let changed = lines[start..=end].iter().any(|l| l.kind() == Kind::Added);
            if !has_list && changed {
                if let Some(number) = lines[end].number() {
                    out.push(Lead::new(
                        number,
                        "effect-dependencies",
                        "This effect has no dependency list, so it runs after every render. If it sets state, that render runs it again, without end. List what it reads, for example `[url]`, or `[]` to run it once.",
                    ));
                }
            }
        }
        out
    }

    /// The whole file with its added lines marked, or without it the lines
    /// of the piece that are in the head.
    fn lines(piece: &Piece, head: Option<&str>) -> Vec<Line> {
        let Some(text) = head else {
            return piece
                .lines()
                .iter()
                .filter(|l| l.kind() != Kind::Removed)
                .cloned()
                .collect();
        };
        text.lines()
            .zip(1u32..)
            .map(|(text, number)| {
                Line::build()
                    .kind(if piece.added_line(number).is_some() {
                        Kind::Added
                    } else {
                        Kind::Context
                    })
                    .number(Some(number))
                    .text(text.to_string())
                    .done()
            })
            .collect()
    }

    /// Follow the brackets from the call's "(", which ends at `at` in line
    /// `start`, to the one closing it: that line, and what stands at the
    /// call's own level.
    fn call(lines: &[Line], start: usize, at: usize) -> Option<(usize, String)> {
        let mut depth = 1i32;
        let mut seen = String::new();
        for (i, line) in lines.iter().enumerate().skip(start) {
            let text = if i == start {
                &line.text()[at..]
            } else {
                &line.text()[..]
            };
            for c in text.chars() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    return Some((i, seen));
                }
                if depth == 1 {
                    seen.push(c);
                }
            }
        }
        None
    }
}
