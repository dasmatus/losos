//! A formula's text as tokens: numbers, names, strings, brackets and
//! operators. Anything else is refused here, before the parser sees it.

/// One token of a formula.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Num(String),
    Ident(String),
    Str(String),
    Op(&'static str),
    Open,
    Close,
    Comma,
    Colon,
}

impl Tok {
    /// The tokens of `src`, or why it has none.
    pub(crate) fn lex(src: &str) -> Result<Vec<Tok>, String> {
        let bytes = src.as_bytes();
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let start = at;
            match bytes[at] {
                byte if byte.is_ascii_whitespace() => at += 1,
                byte if byte.is_ascii_digit() || byte == b'.' => {
                    let mut dot = byte == b'.';
                    at += 1;
                    while at < bytes.len()
                        && (bytes[at].is_ascii_digit() || (bytes[at] == b'.' && !dot))
                    {
                        dot |= bytes[at] == b'.';
                        at += 1;
                    }
                    out.push(Tok::Num(src[start..at].to_string()));
                }
                byte if byte.is_ascii_alphabetic() || byte == b'_' => {
                    at += 1;
                    while at < bytes.len()
                        && (bytes[at].is_ascii_alphanumeric()
                            || bytes[at] == b'_'
                            || bytes[at] == b'.')
                    {
                        at += 1;
                    }
                    out.push(Tok::Ident(src[start..at].to_string()));
                }
                quote @ (b'"' | b'\'') => {
                    let Some(len) = src[at + 1..].bytes().position(|byte| byte == quote) else {
                        return Err("unterminated string".to_string());
                    };
                    out.push(Tok::Str(src[at + 1..at + 1 + len].to_string()));
                    at += len + 2;
                }
                b'(' | b')' | b',' | b';' | b':' => {
                    out.push(match bytes[at] {
                        b'(' => Tok::Open,
                        b')' => Tok::Close,
                        b':' => Tok::Colon,
                        _ => Tok::Comma,
                    });
                    at += 1;
                }
                _ => {
                    let (op, len) = Tok::operator(&bytes[at..])?;
                    out.push(Tok::Op(op));
                    at += len;
                }
            }
        }
        Ok(out)
    }

    /// The operator `rest` starts with, and its length in bytes.
    fn operator(rest: &[u8]) -> Result<(&'static str, usize), String> {
        for op in [">=", "<=", "<>", "!="] {
            if rest.starts_with(op.as_bytes()) {
                return Ok((op, 2));
            }
        }
        let op = match rest[0] {
            b'+' => "+",
            b'-' => "-",
            b'*' => "*",
            b'/' => "/",
            b'%' => "%",
            b'^' => "^",
            b'&' => "&",
            b'=' => "=",
            b'>' => ">",
            b'<' => "<",
            other => return Err(format!("unexpected character {:?}", char::from(other))),
        };
        Ok((op, 1))
    }
}
