use super::*;
use crate::tracker::records::WorkflowState;
use alloc::vec::Vec;

fn ticket(due: Option<&str>) -> Ticket {
    Ticket::build()
        .id(1)
        .project_id(1)
        .key("LOS-1".into())
        .number(1)
        .title("Disk, again".into())
        .body(String::new())
        .state(
            WorkflowState::build()
                .id(1)
                .project_id(1)
                .name("Dropped".into())
                .category(Category::Canceled)
                .color(String::new())
                .position(0)
                .done(),
        )
        .priority(0)
        .estimate(None)
        .assignee(None)
        .creator("eva".into())
        .cycle_id(None)
        .parent_id(None)
        .parent_key(None)
        .due(due.map(ToString::to_string))
        .sort(0.0)
        .repo(None)
        .issue_id(None)
        .labels(Vec::new())
        .comments(0)
        .children(0)
        .children_closed(0)
        .created(String::new())
        .updated(String::new())
        .started_at(None)
        .completed_at(None)
        .canceled_at(None)
        .done()
}

#[test]
fn folding_and_escaping() {
    let mut out = String::new();
    Calendar::fold(&"x".repeat(80), &mut out);
    assert_eq!(out, format!("{}\r\n {}\r\n", "x".repeat(75), "x".repeat(5)));
    assert_eq!(Calendar::escape("a, b; c\nd"), "a\\, b\\; c\\nd");
    assert_eq!(Calendar::next_day("2026-12-31"), "20270101");
}

#[test]
fn an_issue_with_a_due_date_is_an_event() {
    let calendar = Calendar {
        name: "LosOS Repos issues",
        host: "box.local",
        base: "/repos",
        now: DateTime::from_timestamp(1_760_000_100, 0).unwrap(),
    };
    let out = calendar.of(&[ticket(Some("2026-12-31")), ticket(None)]);
    let lines: Vec<&str> = out.split("\r\n").collect();
    assert_eq!(
        lines,
        [
            "BEGIN:VCALENDAR",
            "VERSION:2.0",
            "PRODID:-//LosOS//LosOS Repos issues//EN",
            "CALSCALE:GREGORIAN",
            "X-WR-CALNAME:LosOS Repos issues",
            "BEGIN:VEVENT",
            "UID:los-1@box.local",
            "DTSTAMP:20251009T085500Z",
            "DTSTART;VALUE=DATE:20261231",
            "DTEND;VALUE=DATE:20270101",
            "SUMMARY:LOS-1 Disk\\, again",
            "URL:https://box.local/repos/issues/LOS-1",
            "DESCRIPTION:Dropped\\n\\nhttps://box.local/repos/issues/LOS-1",
            "STATUS:CANCELLED",
            "END:VEVENT",
            "END:VCALENDAR",
            "",
        ]
    );
}
