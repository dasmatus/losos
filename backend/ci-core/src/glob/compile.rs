//! A pattern's text to its parts. `*` matches anything but `/`, `**`
//! anything, `?` zero or one of the character before it, `+` one or more of
//! it, and `[...]` one character of a set (`a-z` ranges).

use alloc::vec::Vec;

/// What one part of a pattern takes.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Atom {
    Char(char),
    Set(Vec<(char, char)>),
    Star,
    DoubleStar,
}

impl Atom {
    /// Whether it takes the character `ch`.
    pub(super) fn takes(&self, ch: char) -> bool {
        match self {
            Atom::Char(own) => *own == ch,
            Atom::Set(ranges) => ranges.iter().any(|(low, high)| *low <= ch && ch <= *high),
            Atom::Star => ch != '/',
            Atom::DoubleStar => true,
        }
    }

    /// The set of what stands between `[` and `]`.
    fn set(inner: &[char]) -> Atom {
        let mut ranges = Vec::new();
        let mut at = 0;
        while at < inner.len() {
            if inner.get(at + 1) == Some(&'-') && at + 2 < inner.len() {
                ranges.push((inner[at], inner[at + 2]));
                at += 3;
            } else {
                ranges.push((inner[at], inner[at]));
                at += 1;
            }
        }
        Atom::Set(ranges)
    }
}

/// How often a part stands there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Count {
    One,
    ZeroOrOne,
    OneOrMore,
}

/// A pattern being read.
pub(super) struct Pattern;

impl Pattern {
    pub(super) fn compile(pattern: &str) -> Vec<(Atom, Count)> {
        let chars: Vec<char> = pattern.chars().collect();
        let mut out: Vec<(Atom, Count)> = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            match chars[at] {
                '*' if chars.get(at + 1) == Some(&'*') => {
                    out.push((Atom::DoubleStar, Count::One));
                    at += 2;
                    // `**/` also matches nothing at all: `**/x` finds `x`.
                    if chars.get(at) == Some(&'/') {
                        out.push((Atom::Char('/'), Count::ZeroOrOne));
                        at += 1;
                    }
                }
                '*' => {
                    out.push((Atom::Star, Count::One));
                    at += 1;
                }
                '?' | '+' if !out.is_empty() => {
                    if let Some(last) = out.last_mut() {
                        last.1 = if chars[at] == '?' {
                            Count::ZeroOrOne
                        } else {
                            Count::OneOrMore
                        };
                    }
                    at += 1;
                }
                '[' => match chars[at..].iter().position(|&ch| ch == ']') {
                    Some(end) if end > 1 => {
                        out.push((Atom::set(&chars[at + 1..at + end]), Count::One));
                        at += end + 1;
                    }
                    _ => {
                        out.push((Atom::Char('['), Count::One));
                        at += 1;
                    }
                },
                '\\' if at + 1 < chars.len() => {
                    out.push((Atom::Char(chars[at + 1]), Count::One));
                    at += 2;
                }
                ch => {
                    out.push((Atom::Char(ch), Count::One));
                    at += 1;
                }
            }
        }
        out
    }
}
