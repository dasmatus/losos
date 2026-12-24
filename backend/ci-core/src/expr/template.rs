//! Text and values of a workflow with `${{ }}` in them, and `if:`.

use super::loose::Loose;
use super::parse::Parser;
use super::Scope;
use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// The end of an expression in text.
struct Braces;

impl Braces {
    /// Where the `}}` that closes an expression is, skipping quoted strings.
    fn closing(text: &str) -> Option<usize> {
        let bytes = text.as_bytes();
        let mut quoted = false;
        for (at, byte) in bytes.iter().enumerate() {
            match byte {
                b'\'' => quoted = !quoted,
                b'}' if !quoted && bytes.get(at + 1) == Some(&b'}') => return Some(at),
                _ => {}
            }
        }
        None
    }
}

impl Scope<'_> {
    /// An `if:`: a bare expression or one in `${{ }}`, with `success() &&`
    /// in front unless it checks the status itself. Missing is `success()`.
    ///
    /// # Errors
    /// What is wrong with the expression.
    pub fn condition(&self, src: Option<&str>) -> Result<bool, String> {
        let src = src.map_or("", str::trim);
        let inner = match src
            .strip_prefix("${{")
            .and_then(|rest| rest.strip_suffix("}}"))
        {
            Some(inner) if !inner.contains("${{") => inner.trim(),
            _ if src.contains("${{") => {
                // Text with expressions in it: the result is a string.
                return Ok(Loose::truthy(&Value::String(self.interpolate(src)?)));
            }
            _ => src,
        };
        let going = !self.failed && !self.cancelled;
        if inner.is_empty() {
            return Ok(going);
        }
        let node = Parser::parse(inner)?;
        let value = node.eval(self)?;
        Ok((node.uses_status() || going) && Loose::truthy(&value))
    }

    /// Replace every `${{ ... }}` in `text` with its value.
    ///
    /// # Errors
    /// What is wrong with an expression, or that one is not closed.
    pub fn interpolate(&self, text: &str) -> Result<String, String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some(start) = rest.find("${{") {
            out.push_str(&rest[..start]);
            let after = &rest[start + 3..];
            let end =
                Braces::closing(after).ok_or_else(|| format!("{text}: a ${{{{ is not closed"))?;
            out.push_str(&Loose::to_text(&self.evaluate(&after[..end])?));
            rest = &after[end + 2..];
        }
        out.push_str(rest);
        Ok(out)
    }

    /// `value` with every string in it interpolated. One whole `${{ }}`
    /// keeps its type, as in `strategy.matrix: ${{ fromJSON(...) }}`.
    ///
    /// # Errors
    /// What is wrong with an expression in it.
    pub fn interpolate_value(&self, value: &Value) -> Result<Value, String> {
        Ok(match value {
            Value::String(text) => {
                let whole = text
                    .trim()
                    .strip_prefix("${{")
                    .and_then(|rest| rest.strip_suffix("}}"));
                match whole {
                    Some(inner) if !inner.contains("${{") && Braces::closing(inner).is_none() => {
                        self.evaluate(inner)?
                    }
                    _ => Value::String(self.interpolate(text)?),
                }
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| self.interpolate_value(item))
                    .collect::<Result<_, _>>()?,
            ),
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(name, item)| Ok((name.clone(), self.interpolate_value(item)?)))
                    .collect::<Result<_, String>>()?,
            ),
            other => other.clone(),
        })
    }
}
