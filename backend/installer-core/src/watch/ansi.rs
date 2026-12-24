//! ANSI escape handling for log lines.

use alloc::string::String;

/// ANSI escape handling for log lines.
pub struct Ansi;

impl Ansi {
    /// Strip ANSI CSI/OSC escapes and carriage returns from a log line.
    #[must_use]
    pub fn strip_ansi(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                match chars.peek() {
                    Some('[') => {
                        chars.next();
                        for next in chars.by_ref() {
                            if ('\x40'..='\x7e').contains(&next) {
                                break;
                            }
                        }
                    }
                    Some(']') => {
                        chars.next();
                        while let Some(next) = chars.next() {
                            if next == '\x07' {
                                break;
                            }
                            if next == '\x1b' && chars.peek() == Some(&'\\') {
                                chars.next();
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            } else if ch != '\r' {
                out.push(ch);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Ansi;

    #[test]
    fn strip_ansi_removes_csi_and_osc() {
        assert_eq!(Ansi::strip_ansi("\x1b[31mred\x1b[0m\r"), "red");
        assert_eq!(Ansi::strip_ansi("\x1b]0;title\x07text"), "text");
    }
}
