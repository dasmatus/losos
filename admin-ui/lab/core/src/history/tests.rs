use crate::diagram::Diagram;
use crate::style::Limit;
use alloc::rc::Rc;
use alloc::{string::ToString, vec};
use serde_json::json;

/// A diagram with document keys of its own and two cards, the first with
/// `text` in it.
fn opened(text: &str) -> Diagram {
    let mut diagram = Diagram::new(1);
    let file = json!({
        "nodes": [
            {"id": "big", "type": "text", "text": text, "x": 0, "y": 0, "width": 100, "height": 100},
            {"id": "small", "type": "text", "text": "", "x": 0, "y": 200, "width": 100, "height": 100},
        ],
        "plugin": {"points": vec![0; 1000]},
    });
    diagram.open(&file.to_string(), "a").unwrap();
    diagram
}

#[test]
fn a_step_shares_what_the_edit_left_alone() {
    let mut diagram = opened("words");
    diagram
        .move_cards(&["small".into()], (5.0, 0.0), 1)
        .unwrap();
    let kept = &diagram.history().undo[0].canvas;
    assert!(Rc::ptr_eq(kept.extra(), diagram.canvas().extra()));
    assert!(Rc::ptr_eq(&kept.nodes()[0], &diagram.canvas().nodes()[0]));
    assert!(!Rc::ptr_eq(&kept.nodes()[1], &diagram.canvas().nodes()[1]));
}

#[test]
fn many_moves_of_a_huge_card_keep_to_the_memory_limit() {
    let size = 4 << 20;
    let mut diagram = opened(&"x".repeat(size));
    for gesture in 1..=40 {
        diagram
            .move_cards(&["big".into()], (1.0, 0.0), gesture)
            .unwrap();
    }
    let kept = diagram.history().undo.len();
    // The newest step shares its card with the canvas of its time.
    assert!(kept <= Limit::UndoBytes.get() / size + 1, "{kept} steps");
    assert!(kept > 2, "{kept} steps");
    for _ in 0..kept {
        diagram.undo().unwrap();
    }
    assert!(diagram.undo().is_err());
}

#[test]
fn small_edits_keep_every_step_up_to_the_count() {
    let mut diagram = opened("words");
    for gesture in 1..=150 {
        diagram
            .move_cards(&["big".into()], (1.0, 0.0), gesture)
            .unwrap();
    }
    assert_eq!(diagram.history().undo.len(), Limit::UndoSteps.get());
}
