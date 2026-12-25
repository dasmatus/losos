//! Which files a review reads, and the comments on one file.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Ask, Comment, FileRow, Finding, Limit, Question};
use crate::reviewer::checks::Checks;
use crate::reviewer::patch::{File, FileKind, Hunk, Piece};

/// A file to review.
pub(super) struct Todo {
    /// Its row in the review's table.
    pub(super) row: usize,
    pub(super) path: String,
    pub(super) pieces: Vec<Piece>,
    /// The whole file in the head, when the caller read it.
    pub(super) head: Option<String>,
}

impl Todo {
    /// How many lines the change adds.
    pub(super) fn changes(&self) -> usize {
        self.pieces.iter().map(Piece::added).sum()
    }
}

/// The plan of a review.
pub(super) struct Plan;

impl Plan {
    /// Why a file is not reviewed, if it is not.
    fn left_out(path: &str, binary: bool) -> Option<&'static str> {
        if binary {
            Some("Not reviewed: not text.")
        } else if FileKind::skipped(path) {
            Some("Not reviewed: written by a tool, or not code.")
        } else {
            None
        }
    }

    /// A row for every file, and the files to review within the budget.
    pub(super) fn files(files: &[File]) -> (Vec<FileRow>, Vec<Todo>) {
        let mut rows: Vec<FileRow> = Vec::new();
        let mut todo: Vec<Todo> = Vec::new();
        let mut budget = Limit::Pieces.value();
        for f in files {
            let Some(path) = f.path.clone() else { continue };
            if let Some(why) = Self::left_out(&path, f.binary) {
                rows.push(FileRow {
                    path,
                    description: why.to_string(),
                    reviewed: false,
                });
                continue;
            }
            let pieces = Piece::cut(&Hunk::parse(&f.patch), Limit::PieceLines.value());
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
            todo.push(Todo {
                row: rows.len() - 1,
                path,
                pieces,
                head: f.head.clone(),
            });
        }
        (rows, todo)
    }

    /// One file's comments: the checks' leads first, then the model's.
    pub(super) fn comments<Model: Ask>(
        ask: &Model,
        title: &str,
        file: &Todo,
    ) -> Result<Vec<Comment>, Model::Error> {
        let mut here: Vec<Comment> = Vec::new();
        for piece in &file.pieces {
            let leads = Checks::leads(&file.path, piece, file.head.as_deref());
            for lead in &leads {
                here.push(Comment {
                    path: file.path.clone(),
                    line: lead.line,
                    body: lead.body(),
                    from_check: true,
                });
            }
            let answer = ask.ask(
                Question::Find.system(),
                &Question::piece(title, &file.path, piece),
                Question::Find.max_tokens(),
            )?;
            for f in Finding::checked(Finding::parse(&answer), piece) {
                if here.iter().any(|c| c.line == f.line) {
                    continue;
                }
                here.push(Comment {
                    path: file.path.clone(),
                    line: f.line,
                    body: f.text,
                    from_check: false,
                });
            }
        }
        here.sort_by_key(|c| (!c.from_check, c.line));
        here.truncate(Limit::FileComments.value());
        here.sort_by_key(|c| c.line);
        Ok(here)
    }
}
