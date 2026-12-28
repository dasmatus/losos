use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::convert::Infallible;

use super::{Ask, Finding, Review, Sentence};
use crate::reviewer::patch::{File, Hunk, Piece};

#[test]
fn findings_are_read_in_the_shapes_a_small_model_writes() {
    let answer = "L15: `let sql = format!(\"x\")` SQL injection; use a parameter.\n\nL17: no quote here at all\n- L23: `for i in 0..=n {` <off by one; use `0..n`.>\nLGTM\nline 9) `x` y";
    let all = Finding::parse(answer);
    assert_eq!(all.len(), 4);
    assert_eq!(all[0].line(), 15);
    assert_eq!(all[0].quote().as_deref(), Some("let sql = format!(\"x\")"));
    assert_eq!(*all[0].text(), "SQL injection; use a parameter.");
    assert_eq!(*all[1].quote(), None);
    assert_eq!(*all[2].text(), "off by one; use `0..n`.");
    assert_eq!(all[3].line(), 9);
}

fn piece() -> Piece {
    let patch = "@@ -10,3 +10,5 @@\n fn a() {\n-    let x = 1;\n+    let sql = format!(\"SELECT * FROM t WHERE a = '{a}'\");\n+    let rows = stmt.query_map([], |r| r.get(0))?;\n     done();\n+    Ok(())\n";
    Piece::cut(&Hunk::parse(patch), 80).remove(0)
}

#[test]
fn findings_that_do_not_hold_up_against_the_diff_are_dropped() {
    let p = piece();
    let kept = Finding::checked(
        Finding::parse(
            "L12: `stmt.query_map([], |r| r.get(0))` passes no parameters; pass `params![a]`.\n\
             L10: `fn a() {` context is not added.\n\
             L13: `done();` this line is not added.\n\
             L12: `stmt.query_map` said twice about the same line.\n\
             L14: `Ok(())` should be `Ok(())` for safety.\n\
             L14: `return Ok(())` the quote is not on the line.\n\
             L14: `Ok(())` short\n\
             L12: `stmt.query_map([], |r| r.get(0))` This is not a real bug, it is fine.\n\
             L40: `x` not in this piece at all.",
        ),
        &p,
    );
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0].line(), 12);
}

struct Recorded {
    answers: RefCell<Vec<&'static str>>,
    asked: RefCell<Vec<(String, String)>>,
}

impl Ask for Recorded {
    type Error = Infallible;

    fn ask(&self, system: &str, user: &str, _max: u32) -> Result<String, Infallible> {
        self.asked
            .borrow_mut()
            .push((system.to_string(), user.to_string()));
        let mut a = self.answers.borrow_mut();
        Ok(if a.is_empty() {
            "LGTM".to_string()
        } else {
            a.remove(0).to_string()
        })
    }
}

#[test]
fn a_review_puts_the_checks_and_the_models_findings_together() {
    let diff = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -10,3 +10,5 @@\n fn a() {\n-    let x = 1;\n+    let sql = format!(\"SELECT * FROM t WHERE a = '{a}'\");\n+    let rows = stmt.query_map([], |r| r.get(0))?;\n     done();\n+    Ok(())\ndiff --git a/Cargo.lock b/Cargo.lock\n--- a/Cargo.lock\n+++ b/Cargo.lock\n@@ -1 +1 @@\n-a\n+b\n";
    let model = Recorded {
        answers: RefCell::new(vec![
            "L11: `format!(\"SELECT * FROM t WHERE a = '{a}'\")` puts a into the SQL text.\nL12: `stmt.query_map([], |r| r.get(0))` runs the query with no parameters; pass `params![a]`.",
            "Builds a query for rows of t that match a.",
        ]),
        asked: RefCell::new(Vec::new()),
    };
    let mut seen = Vec::new();
    let out = Review::run(&model, "Look rows up", &File::all(diff), &mut |d, t| {
        seen.push((d, t));
        true
    })
    .unwrap();
    assert_eq!(seen, vec![(0, 1), (1, 1)]);
    assert_eq!(out.comments().len(), 2);
    assert_eq!(out.comments()[0].line(), 11);
    assert!(out.comments()[0].from_check());
    assert!(out.comments()[0].body().contains("SQL injection"));
    assert_eq!(out.comments()[1].line(), 12);
    assert!(!out.comments()[1].from_check());
    assert_eq!(
        *out.overview(),
        "Builds a query for rows of t that match a."
    );
    assert_eq!(*out.files()[1].path(), "Cargo.lock");
    assert!(!out.files()[1].reviewed());
    let asked = model.asked.borrow();
    assert_eq!(asked.len(), 2, "one file: no overview question");
    // The question does not name the lines a check took (that silenced
    // the 7B model); the model's own L11 finding is dropped instead.
    assert!(!asked[0].1.contains("already commented"));
    assert!(asked[0].1.contains("   12 +     let rows"));
    let body = out.body("qwen2.5-coder:1.5b", false);
    assert!(body.contains("looked at 1 of 2 changed files and left 2 comments"));
    assert!(body.contains("| `src/a.rs` | Builds a query for rows of t that match a. |"));
    assert!(body.contains("The code did not leave it."));
}

#[test]
fn a_review_stops_when_told_and_says_so() {
    let diff = "diff --git a/a.py b/a.py\n--- a/a.py\n+++ b/a.py\n@@ -1 +1,2 @@\n x\n+y = 1\ndiff --git a/b.py b/b.py\n--- a/b.py\n+++ b/b.py\n@@ -1 +1,2 @@\n x\n+z = 2\n";
    let model = Recorded {
        answers: RefCell::new(Vec::new()),
        asked: RefCell::new(Vec::new()),
    };
    let out = Review::run(&model, "t", &File::all(diff), &mut |d, _| d < 1).unwrap();
    assert!(out.stopped());
    assert_eq!(model.asked.borrow().len(), 2, "one file, then it stopped");
}

#[test]
fn a_sentence_is_one_line_and_not_too_long() {
    assert_eq!(
        Sentence::clean("\n\"Adds a thing.\"\nMore.", 100).as_deref(),
        Some("Adds a thing.")
    );
    assert_eq!(
        Sentence::clean("one two three four", 9).as_deref(),
        Some("one two…")
    );
    assert_eq!(Sentence::clean("```rust\nx\n```", 100), None);
}
