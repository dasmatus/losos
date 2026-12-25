//! `git grep` over a repository: what it is asked and what it answers.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The bounds of one repository's search.
#[derive(Clone, Copy, Debug)]
pub enum GrepLimit {
    /// Matching lines kept per file, so one file full of the word does not
    /// fill the whole list.
    PerFile = 2,
    /// Characters of a matching line shown.
    LineWidth = 120,
    /// Bytes of output read from one `git grep`.
    Output = 256 << 10,
}

/// One matching line: its file, its number and its text.
pub type Row = (String, u64, String);

/// A `git grep` on the default branch.
pub struct Grep;

impl Grep {
    /// The arguments that find lines with every one of `terms`, ignoring case.
    #[must_use]
    pub fn args(terms: &[String]) -> Vec<String> {
        let mut args: Vec<String> = ["grep", "-I", "-n", "-i", "-F", "--no-color", "-z"]
            .map(String::from)
            .into();
        args.push(format!("--max-count={}", GrepLimit::PerFile as u32));
        for (index, term) in terms.iter().enumerate() {
            if index > 0 {
                args.push("--and".to_string());
            }
            args.push("-e".to_string());
            args.push(term.clone());
        }
        args.extend(["HEAD", "--"].map(String::from));
        args
    }

    /// `git grep -z` on a tree prints `HEAD:<path>\0<line>\0<text>\n` per match.
    #[must_use]
    pub fn rows(out: &[u8]) -> Vec<Row> {
        let mut rows = Vec::new();
        let mut rest = out;
        while let Some(name_end) = rest.iter().position(|&byte| byte == 0) {
            let Some(line_end) = rest[name_end + 1..]
                .iter()
                .position(|&byte| byte == 0)
                .map(|at| name_end + 1 + at)
            else {
                break;
            };
            let stop = rest[line_end + 1..]
                .iter()
                .position(|&byte| byte == b'\n')
                .map_or(rest.len(), |at| line_end + 1 + at);
            let name = String::from_utf8_lossy(&rest[..name_end]);
            let line = core::str::from_utf8(&rest[name_end + 1..line_end])
                .ok()
                .and_then(|line| line.parse().ok());
            if let (Some((_, path)), Some(line)) = (name.split_once(':'), line) {
                rows.push((
                    path.to_string(),
                    line,
                    String::from_utf8_lossy(&rest[line_end + 1..stop]).into_owned(),
                ));
            }
            rest = rest.get(stop + 1..).unwrap_or(&[]);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::Grep;
    use alloc::string::ToString;

    #[test]
    fn parses_grep_output() {
        let out = b"HEAD:a b.txt\x001\x00hello Tax\nHEAD:d/x:y.md\x0012\x00tax rate\n";
        assert_eq!(
            Grep::rows(out),
            [
                ("a b.txt".to_string(), 1, "hello Tax".to_string()),
                ("d/x:y.md".to_string(), 12, "tax rate".to_string()),
            ]
        );
        assert_eq!(
            Grep::rows(b"garbage"),
            [] as [(alloc::string::String, u64, alloc::string::String); 0]
        );
    }

    #[test]
    fn every_term_must_match() {
        let args = Grep::args(&["tax".to_string(), "-x".to_string()]);
        assert_eq!(
            args[7..],
            [
                "--max-count=2",
                "-e",
                "tax",
                "--and",
                "-e",
                "-x",
                "HEAD",
                "--"
            ]
        );
    }
}
