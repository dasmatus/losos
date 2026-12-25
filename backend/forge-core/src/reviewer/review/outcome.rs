//! What a review came to, and the text it is posted with.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write as _;

use crate::records::{NewLineComment, Side};

/// What became of one changed file.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(description), build)]
pub struct FileRow {
    path: String,
    /// The model's sentence, or why the file was left.
    description: String,
    reviewed: bool,
}

/// A comment on one line of the head.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Comment {
    path: String,
    line: u32,
    body: String,
    /// The box's own check, rather than the model.
    from_check: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Outcome {
    overview: String,
    files: Vec<FileRow>,
    comments: Vec<Comment>,
    /// The review stopped before the end: a newer push, or the setting
    /// was turned off.
    stopped: bool,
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

impl Comment {
    /// The comment as the pull request keeps it: on the head's side.
    #[must_use]
    pub fn on_head(&self) -> NewLineComment {
        NewLineComment::build()
            .path(self.path.clone())
            .line(i64::from(self.line))
            .side(Side::New)
            .body(self.body.clone())
            .done()
    }
}
