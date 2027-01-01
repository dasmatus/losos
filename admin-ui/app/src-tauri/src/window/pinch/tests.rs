use super::*;

#[test]
fn each_event_says_how_far_the_fingers_went_since_the_last() {
    let pinch = Pinch {
        scale: Cell::new(1.0),
    };
    assert_eq!(pinch.grown(false, 1.0), None);
    assert_eq!(pinch.grown(true, 1.5), Some(1.5));
    assert_eq!(pinch.grown(true, 3.0), Some(2.0));
    assert_eq!(pinch.grown(true, 3.0), None);
    assert_eq!(pinch.grown(true, 0.0), None);
    assert_eq!(pinch.grown(true, f64::NAN), None);
    assert_eq!(pinch.grown(true, 1.0), None, "the fingers left");
    assert_eq!(pinch.grown(false, 1.0), None);
    assert_eq!(pinch.grown(true, 0.5), Some(0.5));
}

#[test]
fn the_page_is_told_by_a_call_of_the_script() {
    let told = Pinch::told(10.0, 20.5, 1.25);
    assert!(told.starts_with("(//") && told.ends_with("\n)(10, 20.5, 1.25)"));
    assert!(!told.contains("};\n)"));
}
