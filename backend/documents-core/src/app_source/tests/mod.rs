use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Checked, Names, Problem, SourceText};

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn a_place_is_on_a_line() {
    let text = SourceText::new("const notes = 1;\n\nnotes.map();");
    assert_eq!(text.line_of(0), 1);
    assert_eq!(text.line_of(u32::MAX), 3);
}

#[test]
fn a_long_line_is_cut_for_its_sentence() {
    let long = "č".repeat(81);
    let text = SourceText::new(&long).line_text(1);
    assert_eq!(text.chars().count(), 80);
    assert!(text.ends_with("..."));
    assert_eq!(SourceText::new("  a  ").line_text(1), "a");
    assert_eq!(SourceText::new("a").line_text(9), "");
}

#[test]
fn the_entry_is_app_or_the_last_component() {
    assert_eq!(Names::entry(&strings(&["App", "Later"])), Some("App"));
    assert_eq!(
        Names::entry(&strings(&["Header", "TodoApp", "helper"])),
        Some("TodoApp")
    );
    assert_eq!(Names::entry(&strings(&["helper"])), None);
}

#[test]
fn react_and_losos_are_the_only_packages() {
    for known in ["react", "react-dom/client", "@losos/ui", "losos/data"] {
        assert!(Names::is_known_package(known), "{known}");
    }
    assert!(!Names::is_known_package("@mui/material"));
}

#[test]
fn a_stopped_check_is_one_sentence_and_a_script_mounts_its_entry() {
    let stopped = Checked::stopped(&Problem::Syntax {
        line: 3,
        message: "Unexpected token.",
        text: "go(}",
    });
    assert!(!stopped.ok());
    assert_eq!(
        *stopped.problems(),
        ["Line 3 has a syntax error (Unexpected token): go(}"]
    );
    let script = Checked::mounted("let x;", "TodoApp");
    assert!(script.contains("{\nlet x;\nwindow.LosOS.mount(TodoApp);\n}"));
    assert!(script.contains("const { useCollection, useStored, losos } = window.LosOS;"));
}
