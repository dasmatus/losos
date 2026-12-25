//! What the installer reads from other programs and from the kernel, and
//! what it writes to curl's configuration, as text in and values out.

mod proc_stat;
mod terminal;

pub use proc_stat::ProcStat;
pub use terminal::Terminal;

use alloc::format;
use alloc::string::String;

/// A line of curl's configuration, read from its standard input.
pub struct CurlConfig;

impl CurlConfig {
    /// A config line's value, quoted.
    #[must_use]
    pub fn quoted(value: &str) -> String {
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace('\n', "\\n")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::CurlConfig;

    #[test]
    fn curl_config_values_are_quoted() {
        assert_eq!(
            CurlConfig::quoted("a \"b\" \\ c\nd"),
            r#""a \"b\" \\ c\nd""#
        );
    }
}
