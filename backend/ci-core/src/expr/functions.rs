//! The functions: `contains`, `startsWith`, `endsWith`, `format`, `join`,
//! `toJSON`, `fromJSON`, `hashFiles` and the four status checks. String
//! comparisons ignore case.

use super::loose::Loose;
use super::Scope;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// A call with its arguments worked out.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Call<'a> {
    args: &'a [Value],
    scope: &'a Scope<'a>,
}

impl Call<'_> {
    fn arg(&self, at: usize) -> Value {
        self.args.get(at).cloned().unwrap_or(Value::Null)
    }

    /// An argument as text, in lower case.
    fn text(&self, at: usize) -> String {
        Loose::to_text(&self.arg(at)).to_lowercase()
    }

    /// What the function `name` answers.
    pub(super) fn run(&self, name: &str) -> Result<Value, String> {
        let scope = self.scope;
        Ok(match name {
            "success" => Value::Bool(!scope.failed && !scope.cancelled),
            "failure" => Value::Bool(scope.failed && !scope.cancelled),
            "cancelled" => Value::Bool(scope.cancelled),
            "always" => Value::Bool(true),
            "contains" => Value::Bool(match self.arg(0) {
                Value::Array(items) => {
                    let wanted = self.arg(1);
                    items.iter().any(|item| Loose::loose_eq(item, &wanted))
                }
                _ => self.text(0).contains(&self.text(1)),
            }),
            "startswith" => Value::Bool(self.text(0).starts_with(&self.text(1))),
            "endswith" => Value::Bool(self.text(0).ends_with(&self.text(1))),
            "format" => self.format()?,
            "join" => self.join(),
            "tojson" => {
                Value::String(serde_json::to_string_pretty(&self.arg(0)).unwrap_or_default())
            }
            "fromjson" => serde_json::from_str(&Loose::to_text(&self.arg(0)))
                .map_err(|err| format!("fromJSON: {err}"))?,
            "hashfiles" => {
                let patterns: Vec<String> = self.args.iter().map(Loose::to_text).collect();
                Value::String(scope.hash_files.map_or_default(|hash| hash(&patterns)))
            }
            other => return Err(format!("there is no function {other}()")),
        })
    }

    fn join(&self) -> Value {
        let sep = if self.args.len() > 1 {
            Loose::to_text(&self.arg(1))
        } else {
            ",".into()
        };
        match self.arg(0) {
            Value::Array(items) => Value::String(
                items
                    .iter()
                    .map(Loose::to_text)
                    .collect::<Vec<_>>()
                    .join(&sep),
            ),
            other => Value::String(Loose::to_text(&other)),
        }
    }

    /// `format('{0} and {1}', a, b)`; `{{` and `}}` are the braces themselves.
    fn format(&self) -> Result<Value, String> {
        let Some(Value::String(fmt)) = self.args.first() else {
            return Ok(Value::String(
                self.args.first().map_or_default(Loose::to_text),
            ));
        };
        let chars: Vec<char> = fmt.chars().collect();
        let mut out = String::new();
        let mut at = 0;
        while at < chars.len() {
            match chars[at] {
                '{' if chars.get(at + 1) == Some(&'{') => {
                    out.push('{');
                    at += 2;
                }
                '}' if chars.get(at + 1) == Some(&'}') => {
                    out.push('}');
                    at += 2;
                }
                '{' => {
                    let end = chars[at..]
                        .iter()
                        .position(|&ch| ch == '}')
                        .ok_or("format: a { is not closed")?;
                    let digits: String = chars[at + 1..at + end].iter().collect();
                    let place: usize = digits
                        .trim()
                        .parse()
                        .map_err(|_| "format: {N} takes a number")?;
                    let value = self
                        .args
                        .get(place + 1)
                        .map(Loose::to_text)
                        .ok_or("format: fewer arguments than placeholders")?;
                    out.push_str(&value);
                    at += end + 1;
                }
                ch => {
                    out.push(ch);
                    at += 1;
                }
            }
        }
        Ok(Value::String(out))
    }
}
