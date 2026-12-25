//! SQL text put together from values.

use super::{Code, Lead};

/// The check for SQL injection.
pub(super) struct Sql;

impl Sql {
    /// SQL text put together from values, rather than values passed as
    /// parameters.
    pub(super) fn check(number: u32, text: &str, lang: &str) -> Option<Lead> {
        let code = Code::part(text, lang);
        let upper = code.to_ascii_uppercase();
        let statement = ["SELECT ", "INSERT INTO ", "UPDATE ", "DELETE FROM "]
            .iter()
            .any(|k| upper.contains(k))
            && [" FROM ", " WHERE ", " SET ", " VALUES", " INTO "]
                .iter()
                .any(|k| upper.contains(k));
        if !statement {
            return None;
        }
        let built = match lang {
            "Rust" => code.contains("format!(") && Code::has_placeholder(code, '{', '}'),
            "Python" => {
                code.contains("f\"") && Code::has_placeholder(code, '{', '}')
                    || code.contains("f'") && Code::has_placeholder(code, '{', '}')
                    || code.contains(".format(")
                    || code.contains("\" % ")
                    || code.contains("' % ")
                    || Code::concatenated(code)
            }
            "TypeScript" | "TypeScript (React)" | "JavaScript" | "JavaScript (React)" => {
                code.contains("${") || Code::concatenated(code)
            }
            "Go" => code.contains("fmt.Sprintf(") || Code::concatenated(code),
            "Java" | "Kotlin" | "C#" | "PHP" => {
                Code::concatenated(code) || code.contains("String.format(")
            }
            _ => false,
        };
        built.then(|| {
        Lead::new(
            number,
            "sql",
            "The SQL text is built from a value, so a quote in that value changes the query (SQL injection). Pass the value as a query parameter instead.",
        )
    })
    }
}
