//! `git grep`: lines of a commit that hold some words.

use super::words::Words;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One search of one commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grep<'a> {
    pub commit: &'a str,
    /// Plain text, no pattern, any case.
    pub needle: &'a str,
    /// The files to look in.
    pub pathspec: &'a str,
    /// The most lines from each file.
    pub per_file: usize,
}

impl Grep<'_> {
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let max = format!("--max-count={}", self.per_file);
        Words::of(&[
            "grep",
            "-I",
            "-n",
            "-z",
            "-i",
            "-F",
            &max,
            "-e",
            self.needle,
            self.commit,
            "--",
            self.pathspec,
        ])
    }

    /// The answer to [`Grep::args`]: `(path, line, text)` each.
    ///
    /// # Errors
    /// What git said; an exit code of 1 is "nothing matched".
    pub fn parse(
        &self,
        code: i32,
        out: &str,
        err: &str,
    ) -> Result<Vec<(String, usize, String)>, String> {
        match code {
            0 => {}
            1 => return Ok(Vec::new()),
            _ => return Err(format!("git grep failed: {}", err.trim())),
        }
        let prefix = format!("{}:", self.commit);
        Ok(out
            .lines()
            .filter_map(|found| {
                let mut fields = found.splitn(3, '\0');
                let path = fields.next()?.strip_prefix(&prefix)?.to_string();
                let line = fields.next()?.parse().ok()?;
                Some((path, line, fields.next()?.to_string()))
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Grep;

    #[test]
    fn a_hit_is_a_path_a_line_and_its_text() {
        let grep = Grep {
            commit: "ab",
            needle: "water",
            pathspec: "*.md",
            per_file: 3,
        };
        let hits = grep
            .parse(0, "ab:Home.md\x002\x00Water the beans.\nab:odd\n", "")
            .unwrap();
        assert_eq!(hits, [("Home.md".into(), 2, "Water the beans.".into())]);
        assert_eq!(grep.parse(1, "", "").unwrap().len(), 0);
        assert_eq!(
            grep.parse(2, "", "fatal: x\n").unwrap_err(),
            "git grep failed: fatal: x"
        );
        assert_eq!(grep.args()[6..9], ["--max-count=3", "-e", "water"]);
    }
}
