//! Which files a review reads, and the comments on one file.

use super::{
    checked, lead_body, left_out, parse_findings, piece_question, Ask, Comment, FileRow, FIND,
    MAX_PER_FILE, MAX_PIECES, PIECE_LINES,
};
use crate::forge::reviewer::{checks, patch, patch::Piece};

/// A file to review: its row, path, pieces and head commit.
pub(super) type Todo = (usize, String, Vec<Piece>, Option<String>);

/// The plan of a review.
pub(super) struct Plan;

impl Plan {
    /// A row for every file, and the files to review within the budget.
    pub(super) fn files(files: &[patch::File]) -> (Vec<FileRow>, Vec<Todo>) {
        let mut rows: Vec<FileRow> = Vec::new();
        let mut todo: Vec<Todo> = Vec::new();
        let mut budget = MAX_PIECES;
        for f in files {
            let Some(path) = f.path.clone() else { continue };
            if let Some(why) = left_out(&path, f.binary) {
                rows.push(FileRow {
                    path,
                    description: why.to_string(),
                    reviewed: false,
                });
                continue;
            }
            let pieces = patch::pieces(&patch::parse(&f.patch), PIECE_LINES);
            if pieces.is_empty() {
                rows.push(FileRow {
                    path,
                    description: "Only removes lines.".to_string(),
                    reviewed: false,
                });
                continue;
            }
            if pieces.len() > budget {
                rows.push(FileRow {
                    path,
                    description: "Not reviewed: the pull request is larger than one review covers."
                        .to_string(),
                    reviewed: false,
                });
                budget = 0;
                continue;
            }
            budget -= pieces.len();
            rows.push(FileRow {
                path: path.clone(),
                description: String::new(),
                reviewed: true,
            });
            todo.push((rows.len() - 1, path, pieces, f.head.clone()));
        }
        (rows, todo)
    }

    /// One file's comments: the checks' leads first, then the model's.
    pub(super) fn comments(
        ask: &dyn Ask,
        title: &str,
        path: &str,
        pieces: &[Piece],
        head: Option<&str>,
    ) -> anyhow::Result<Vec<Comment>> {
        let mut here: Vec<Comment> = Vec::new();
        for piece in pieces {
            let leads = checks::leads(path, piece, head);
            for lead in &leads {
                here.push(Comment {
                    path: path.to_string(),
                    line: lead.line,
                    body: lead_body(lead),
                    from_check: true,
                });
            }
            let answer = ask.ask(FIND, &piece_question(title, path, piece), 300)?;
            for f in checked(parse_findings(&answer), piece) {
                if here.iter().any(|c| c.line == f.line) {
                    continue;
                }
                here.push(Comment {
                    path: path.to_string(),
                    line: f.line,
                    body: f.text,
                    from_check: false,
                });
            }
        }
        here.sort_by_key(|c| (!c.from_check, c.line));
        here.truncate(MAX_PER_FILE);
        here.sort_by_key(|c| c.line);
        Ok(here)
    }
}
