use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{Checked, Names, Problem, SourceText};

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn a_name_is_found_as_a_word_and_not_inside_another() {
    let text = SourceText::new("const notes2 = 1;\nconst $notes = 2;\nnotes.map();");
    assert_eq!(text.first_use("notes"), Some(3));
    assert_eq!(text.first_use("missing"), None);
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
fn unknown_names_are_told_in_line_order_and_known_ones_left_out() {
    let text = SourceText::new("useFetch();\nalert(rowz);\n<Grid />;");
    let said = text.unknown_names(strings(&[
        "Grid", "rowz", "alert", "useFetch", "Math", "useState", "Page", "losos", "gone",
    ]));
    assert_eq!(said.len(), 5);
    assert_eq!(
        said[0],
        "gone is used but never defined. Define it, or use a name that exists."
    );
    assert_eq!(
        said[1],
        "Line 1: there is no hook called useFetch. Use useState, useEffect, useMemo, useRef, useCallback or useCollection or useStored."
    );
    assert_eq!(
        said[2],
        "Line 2: alert does not work in an app on the box; show the message in the page, for example in a <Text>."
    );
    assert!(said[3].starts_with("Line 2: rowz is used"));
    assert!(said[4]
        .starts_with("Line 3: there is no component called Grid. The components are Page, Card,"));
}

#[test]
fn losos_members_the_frame_lacks_are_named_once() {
    let text = SourceText::new("losos.lang;\nlosos.data; losos.data;\nmylosos.x; a.losos.y;");
    assert_eq!(
        text.unknown_members(),
        ["Line 2: losos.data does not exist. losos has only metric, lang and user."]
    );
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
