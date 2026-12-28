//! Reads a kind as `api/*.json` writes it.

use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};

use super::{Kind, Signature, Takes};

impl Kind {
    pub(crate) fn read(written: &str) -> Kind {
        let written = written.trim();
        if let Some(signature) = Signature::read(written) {
            return Kind::Function(Box::new(signature));
        }
        let mut one_of: Vec<&str> = Self::parts(written, '|');
        one_of.retain(|part| !matches!(*part, "null" | "undefined"));
        if one_of.len() > 1 {
            let texts = one_of.iter().map(|part| part.trim_matches('"').to_string());
            return Kind::Choice(texts.collect());
        }
        let one = one_of.first().copied().unwrap_or_default();
        if let Some(item) = one.strip_suffix("[]") {
            return Kind::List(Box::new(Kind::read(item)));
        }
        if let Some(inner) = Self::between(one, "Promise<", '>') {
            return Kind::Promise(Box::new(Kind::read(inner)));
        }
        if let Some(inner) = Self::between(one, "[", ']') {
            return Kind::Pair(
                Self::parts(inner, ',')
                    .into_iter()
                    .map(Kind::read)
                    .collect(),
            );
        }
        if let Some(inner) = Self::between(one, "(", ')') {
            return Kind::read(inner);
        }
        match one {
            "any" | "void" | "" => Kind::Any,
            "string" => Kind::Text,
            "number" => Kind::Number,
            "boolean" => Kind::Truth,
            _ => match one.strip_prefix('@') {
                Some(argument) => Kind::Argument(argument.to_string()),
                None => Kind::Named(one.to_string()),
            },
        }
    }

    fn between<'a>(written: &'a str, open: &str, close: char) -> Option<&'a str> {
        written.strip_prefix(open)?.strip_suffix(close)
    }

    /// The parts between a sign that stands in no bracket and no text.
    pub(super) fn parts(written: &str, between: char) -> Vec<&str> {
        let mut parts = Vec::new();
        let (mut depth, mut from, mut before) = (0_usize, 0, ' ');
        for (at, letter) in written.char_indices() {
            match letter {
                '(' | '[' | '<' | '{' => depth += 1,
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                '>' if before != '=' => depth = depth.saturating_sub(1),
                _ if letter == between && depth == 0 => {
                    parts.push(written[from..at].trim());
                    from = at + letter.len_utf8();
                }
                _ => {}
            }
            before = letter;
        }
        parts.push(written[from..].trim());
        parts.retain(|part| !part.is_empty());
        parts
    }
}

impl Signature {
    /// `(name: kind, other?: kind) => kind`.
    fn read(written: &str) -> Option<Signature> {
        let rest = written.strip_prefix('(')?;
        let mut depth = 1_usize;
        let end = rest.find(|letter| {
            match letter {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            depth == 0
        })?;
        let gives = rest[end + 1..].trim_start().strip_prefix("=>")?.trim();
        let takes = Kind::parts(&rest[..end], ',').into_iter().map(Takes::read);
        Some(Signature {
            takes: takes.collect(),
            gives: Kind::read(gives),
            says: gives.replace('@', ""),
        })
    }
}

impl Takes {
    fn read(written: &str) -> Takes {
        let (name, kind) = written.split_once(':').unwrap_or((written, "any"));
        Takes {
            name: name.trim_end_matches('?').to_string(),
            needed: !name.ends_with('?'),
            kind: Kind::read(kind),
            says: String::from(written).replace('@', ""),
        }
    }
}
