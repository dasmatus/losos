//! One review, start to finish: the box's checks and the model's questions
//! over each file, the model's answers held to what the diff shows, and
//! the review that comes out of it.
//!
//! The model is asked three kinds of question, each short, each with a
//! fixed answer shape a 1.5B model keeps to:
//!
//!   * per piece of a file: which added lines have a bug, as
//!     ``L<n>: `<code>` <why and the fix>``, or `LGTM`;
//!   * per file: one sentence on what the change does;
//!   * once: two sentences on what the whole pull request does.
//!
//! What it says about a line is kept only when the line is one the pull
//! request adds, in the piece it was shown, and the code it quotes is on
//! that line. That is what turns most of a small model's invented findings
//! into nothing rather than into comments.

use super::checks::Lead;
use super::patch::{self, Piece};
use std::fmt::Write as _;

mod plan;
use plan::Plan;

/// The longest piece of a file the model is shown, in lines. A small model
/// reads short pieces better, and at about 45 tokens a second on two cores
/// each one costs some 10 to 20 seconds.
pub const PIECE_LINES: usize = 80;
/// The most pieces one review asks about. A larger pull request is reviewed
/// in its first files, and the review says which ones it left.
pub const MAX_PIECES: usize = 24;
/// The most comments one file gets, and one review.
pub const MAX_PER_FILE: usize = 4;
pub const MAX_COMMENTS: usize = 12;

/// Asks the model one question. The real one is [`super::model`]; tests
/// answer from recordings.
pub trait Ask {
    /// # Errors
    /// When the work it names fails; the error says why.
    fn ask(&self, system: &str, user: &str, max_tokens: u32) -> anyhow::Result<String>;
}

impl Ask for super::model::Config {
    fn ask(&self, system: &str, user: &str, max_tokens: u32) -> anyhow::Result<String> {
        super::model::ask(self, system, user, max_tokens, false).map(|r| r.text)
    }
}

pub const FIND: &str = "\
You are a careful code reviewer. You see one file of a pull request. Every line starts with its line number. \"+\" marks a line the pull request adds; \"-\" marks a removed line; other lines are unchanged context.

Report only real bugs in the \"+\" lines: wrong logic, off-by-one, crashes, injection, path traversal, unquoted shell variables, values used before they exist. Do not report style, naming, comments, tests or missing documentation. Do not describe what the code does. Most changes have no bug.

Write each bug on its own line, at most three, exactly like this:
L<line number>: `<the exact code on that line that is wrong>` <why it is wrong and the fix, one sentence>

Example:
L42: `for i in 0..=len {` reads one item past the end; use `0..len`.

If there is no bug, write only:
LGTM";

pub const DESCRIBE: &str = "\
You describe one file's changes in a pull request for a reviewer. Every line starts with its line number. \"+\" marks a line the pull request adds, \"-\" a removed line, the rest is unchanged context.
Answer with one sentence of at most 20 words saying what the change does, starting with a verb (for example \"Adds\", \"Fixes\", \"Moves\"). Do not name the file. No code, no line numbers, no judgement.";

pub const OVERVIEW: &str = "\
You write the overview of a pull request for its reviewers, from its title and a one-line description of each changed file.
Answer with at most two plain sentences on what the pull request does as a whole. No lists, no headings, no judgement, no file names.";

/// One file as the review sees it.
#[derive(Debug, Clone)]
pub struct FileChange {
    pub path: String,
    pub patch: String,
}

/// What became of one changed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub path: String,
    /// The model's sentence, or why the file was left.
    pub description: String,
    pub reviewed: bool,
}

/// A comment on one line of the head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub path: String,
    pub line: u32,
    pub body: String,
    /// The box's own check, rather than the model.
    pub from_check: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub overview: String,
    pub files: Vec<FileRow>,
    pub comments: Vec<Comment>,
    /// The review stopped before the end: a newer push, or the setting
    /// was turned off.
    pub stopped: bool,
}

impl Outcome {
    /// The review's own text: the overview, then a table of the files.
    /// `since_last`: only the commits since the last review were looked at.
    #[must_use]
    pub fn body(&self, model: &str, since_last: bool) -> String {
        let reviewed = self.files.iter().filter(|f| f.reviewed).count();
        let mut out = String::from("## Pull request overview\n\n");
        if !self.overview.is_empty() {
            out.push_str(&self.overview);
            out.push_str("\n\n");
        }
        let comments = match self.comments.len() {
            0 => "found nothing to comment on".to_string(),
            1 => "left 1 comment".to_string(),
            n => format!("left {n} comments"),
        };
        if since_last {
            out.push_str("These are the commits pushed since the last review.\n\n");
        }
        let _ = write!(
            out,
            "LosOS Reviewer looked at {reviewed} of {} changed {} and {comments}.\n\n",
            self.files.len(),
            if self.files.len() == 1 {
                "file"
            } else {
                "files"
            }
        );
        if !self.files.is_empty() {
            out.push_str("| File | Description |\n| --- | --- |\n");
            for f in &self.files {
                let _ = writeln!(
                    out,
                    "| `{}` | {} |",
                    f.path.replace('|', "\\|"),
                    f.description.replace('|', "\\|").replace('\n', " ")
                );
            }
            out.push('\n');
        }
        let _ = write!(
            out,
            "Reviewed on this box by {model}. The code did not leave it."
        );
        out
    }
}

/// A finding the model wrote, before it is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: u32,
    pub quote: Option<String>,
    pub text: String,
}

/// Read the model's answer to [`FIND`] into findings, as written.
pub fn parse_findings(answer: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for raw in answer.lines() {
        let line = raw.trim().trim_start_matches(['-', '*', ' ']);
        let rest = line
            .strip_prefix('L')
            .or_else(|| line.strip_prefix("Line "))
            .or_else(|| line.strip_prefix("line "))
            .unwrap_or(line);
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let Ok(n) = digits.parse::<u32>() else {
            continue;
        };
        let after = rest[digits.len()..].trim_start();
        let Some(after) = after
            .strip_prefix(':')
            .or_else(|| after.strip_prefix('.'))
            .or_else(|| after.strip_prefix(')'))
            .or_else(|| after.strip_prefix(" -"))
        else {
            continue;
        };
        let after = after.trim();
        let (quote, text) = match after.strip_prefix('`') {
            Some(q) => match q.find('`') {
                Some(end) => (Some(q[..end].to_string()), q[end + 1..].trim()),
                None => (None, after),
            },
            None => (None, after),
        };
        let text = text
            .trim_start_matches(['-', ':', '–', ' '])
            .trim_start_matches('<')
            .trim_end_matches('>')
            .trim();
        out.push(Finding {
            line: n,
            quote,
            text: text.to_string(),
        });
    }
    out
}

fn squeeze(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Words a model uses when it says a line is fine, which it then files as
/// a finding anyway.
const NOT_A_BUG: [&str; 7] = [
    "not a bug",
    "not a real bug",
    "is correct",
    "is fine",
    "no issue",
    "no bug",
    "lgtm",
];

/// Keep the findings that hold up against the piece: an added line, the
/// quoted code on it, something said that is not the code again or a
/// change to nothing.
pub fn checked(findings: Vec<Finding>, piece: &Piece) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for f in findings {
        let Some(line) = piece.added_line(f.line) else {
            continue;
        };
        let Some(quote) = f.quote.as_deref().map(squeeze) else {
            continue;
        };
        let code = squeeze(&line.text);
        if quote.chars().count() < 4.min(code.chars().count()) || !code.contains(&quote) {
            continue;
        }
        let text = f.text.trim();
        let lower = text.to_lowercase();
        if text.chars().count() < 12 || NOT_A_BUG.iter().any(|w| lower.contains(w)) {
            continue;
        }
        // "should be `x`" where x is the line as it is: no change at all.
        if let Some(start) = text.find('`') {
            if let Some(len) = text[start + 1..].find('`') {
                let proposed = squeeze(&text[start + 1..start + 1 + len]);
                if proposed == quote || proposed == code {
                    continue;
                }
            }
        }
        if out.iter().any(|o| o.line == f.line) {
            continue;
        }
        out.push(Finding {
            text: text.to_string(),
            ..f
        });
    }
    out.truncate(3);
    out
}

/// The comment for a check's lead.
fn lead_body(lead: &Lead) -> String {
    match &lead.suggestion {
        Some(fixed) => format!("{}\n\n```suggestion\n{fixed}\n```", lead.message),
        None => lead.message.clone(),
    }
}

/// The question about one piece. It does not say what the checks found:
/// told that a line already has a comment, 7B answered LGTM for the whole
/// piece, bugs on other lines included. A finding on a line a check took
/// is dropped afterwards instead.
pub(crate) fn piece_question(title: &str, path: &str, piece: &Piece) -> String {
    format!(
        "Pull request: {title}\nFile: {path} ({})\n\n{}",
        patch::language(path),
        piece.render()
    )
}

/// The model's one-sentence description, tidied; `None` when it wrote
/// something else.
pub fn clean_sentence(answer: &str, max_chars: usize) -> Option<String> {
    let first = answer.lines().map(str::trim).find(|l| !l.is_empty())?;
    if first.starts_with("```") {
        return None;
    }
    let text = first.trim_matches(['"', '*', '`']).trim();
    let text = text.strip_prefix("Summary:").unwrap_or(text).trim();
    if text.is_empty() || text.contains("```") {
        return None;
    }
    let mut out: String = text.chars().take(max_chars).collect();
    if out.chars().count() < text.chars().count() {
        if let Some(cut) = out.rfind(' ') {
            out.truncate(cut);
        }
        out.push('…');
    }
    Some(out)
}

/// Why a file is not reviewed, if it is not.
fn left_out(path: &str, binary: bool) -> Option<&'static str> {
    if binary {
        Some("Not reviewed: not text.")
    } else if patch::skipped(path) {
        Some("Not reviewed: written by a tool, or not code.")
    } else {
        None
    }
}

/// Review the files. `progress(done, total)` is called after each file and
/// answers whether to go on.
/// # Errors
/// When the work it names fails; the error says why.
pub fn run(
    ask: &dyn Ask,
    title: &str,
    files: &[patch::File],
    progress: &mut dyn FnMut(usize, usize) -> bool,
) -> anyhow::Result<Outcome> {
    let (mut rows, todo) = Plan::files(files);
    let total = todo.len();
    let mut comments: Vec<Comment> = Vec::new();
    let mut stopped = !progress(0, total);
    for (done, (row, path, pieces, head)) in todo.iter().enumerate() {
        if stopped {
            break;
        }
        let here = Plan::comments(ask, title, path, pieces, head.as_deref())?;
        comments.extend(here);

        let first = &pieces[0];
        let said = ask.ask(DESCRIBE, &piece_question(title, path, first), 60)?;
        rows[*row].description = clean_sentence(&said, 160)
            .unwrap_or_else(|| format!("Changes {} lines.", count_changes(pieces)));
        stopped = !progress(done + 1, total);
    }
    if stopped {
        return Ok(Outcome {
            overview: String::new(),
            files: rows,
            comments: Vec::new(),
            stopped: true,
        });
    }
    comments.sort_by_key(|c| !c.from_check);
    comments.truncate(MAX_COMMENTS);
    comments.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));

    let described: Vec<String> = rows
        .iter()
        .filter(|r| r.reviewed)
        .map(|r| format!("- {}", r.description))
        .collect();
    // One file: its sentence says it all, and the question is saved.
    let overview = if described.len() < 2 {
        rows.iter()
            .find(|r| r.reviewed)
            .map(|r| r.description.clone())
            .unwrap_or_default()
    } else {
        let said = ask.ask(
            OVERVIEW,
            &format!("Title: {title}\n\nFiles:\n{}", described.join("\n")),
            90,
        )?;
        clean_sentence(&said, 400).unwrap_or_default()
    };
    Ok(Outcome {
        overview,
        files: rows,
        comments,
        stopped: false,
    })
}

fn count_changes(pieces: &[Piece]) -> usize {
    pieces.iter().map(Piece::added).sum()
}

#[cfg(test)]
mod tests;
