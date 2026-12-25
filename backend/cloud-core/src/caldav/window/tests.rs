use super::*;

#[test]
fn a_time_range_keeps_what_overlaps() {
    let covers = |first, last, start, end| {
        Window {
            component: None,
            start: Some(start),
            end: Some(end),
        }
        .covers(first, last)
    };
    assert!(covers(Some(10), Some(20), 15, 30));
    assert!(!covers(Some(10), Some(20), 20, 30));
    assert!(!covers(Some(30), Some(40), 0, 30));
    assert!(covers(Some(10), None, 1000, 2000));
    assert!(covers(None, None, 1000, 2000));
    assert!(covers(Some(20), Some(20), 20, 30));
}

#[test]
fn a_component_is_the_one_asked_for_or_any() {
    let tasks = Window {
        component: Some("VTODO".into()),
        ..Window::default()
    };
    assert!(tasks.takes(Some("VTODO"), None, None));
    assert!(!tasks.takes(Some("VEVENT"), None, None));
    assert!(!tasks.takes(None, None, None));
    assert!(Window::default().takes(None, None, None));
}
