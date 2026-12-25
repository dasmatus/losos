use super::*;
use crate::tracker::records::{Label, WorkflowState};
use alloc::format;
use alloc::string::ToString;
use alloc::vec;

fn ticket(id: i64, cat: Category, prio: i64, assignee: Option<&str>) -> Ticket {
    Ticket {
        id,
        project_id: 1,
        key: format!("LOS-{id}"),
        number: id,
        title: format!("Issue {id} about backups"),
        body: String::new(),
        state: WorkflowState {
            id: cat as i64,
            project_id: 1,
            name: cat.as_str().into(),
            category: cat,
            color: String::new(),
            position: 0,
        },
        priority: prio,
        estimate: None,
        assignee: assignee.map(str::to_string),
        creator: "matus".into(),
        cycle_id: None,
        parent_id: None,
        parent_key: None,
        due: None,
        sort: -f64::from(i32::try_from(id).unwrap()),
        repo: None,
        issue_id: None,
        labels: vec![Label {
            id: 1,
            name: "bug".into(),
            color: String::new(),
            description: String::new(),
        }],
        comments: 0,
        children: 0,
        children_closed: 0,
        created: format!("2026-10-{id:02}"),
        updated: format!("2026-10-{id:02}"),
        started_at: None,
        completed_at: None,
        canceled_at: None,
    }
}

fn cx() -> Context<'static> {
    Context {
        me: Some("eva"),
        today: "2026-10-22",
        cycles: &[],
    }
}

#[test]
fn my_active_issues() {
    let f = FilterQuery {
        assignee: Some("me".into()),
        category: Some("active".into()),
        ..Default::default()
    }
    .into_filter()
    .unwrap();
    assert!(f.matches(&ticket(1, Category::Started, 0, Some("eva")), "LOS", &cx()));
    assert!(!f.matches(&ticket(2, Category::Done, 0, Some("eva")), "LOS", &cx()));
    assert!(!f.matches(
        &ticket(3, Category::Started, 0, Some("matus")),
        "LOS",
        &cx()
    ));
    assert!(!f.matches(&ticket(4, Category::Started, 0, None), "LOS", &cx()));
}

#[test]
fn words_keys_and_labels() {
    let f = Filter {
        words: Some("LOS-3".into()),
        ..Default::default()
    };
    assert!(f.matches(&ticket(3, Category::Backlog, 0, None), "LOS", &cx()));
    assert!(!f.matches(&ticket(4, Category::Backlog, 0, None), "LOS", &cx()));
    let f = Filter {
        words: Some("about BACKUPS".into()),
        label: vec!["Bug".into()],
        ..Default::default()
    };
    assert!(f.matches(&ticket(4, Category::Backlog, 0, None), "LOS", &cx()));
    assert!(FilterQuery {
        priority: Some("x".into()),
        ..Default::default()
    }
    .into_filter()
    .is_err());
}

#[test]
fn a_list_of_keys_picks_those_issues_and_a_limit_is_a_number() {
    let f = FilterQuery {
        key: Some("los-3, LOS-5".into()),
        limit: Some("2".into()),
        ..Default::default()
    }
    .into_filter()
    .unwrap();
    assert_eq!(f.limit, Some(2));
    assert!(f.matches(&ticket(3, Category::Done, 0, None), "LOS", &cx()));
    assert!(f.matches(&ticket(5, Category::Backlog, 0, None), "LOS", &cx()));
    assert!(!f.matches(&ticket(4, Category::Backlog, 0, None), "LOS", &cx()));
    for bad in ["0", "-1", "many"] {
        assert!(FilterQuery {
            limit: Some(bad.into()),
            ..Default::default()
        }
        .into_filter()
        .is_err());
    }
}

#[test]
fn priority_order_puts_urgent_first_and_none_last() {
    let mut l = vec![
        ticket(1, Category::Started, 0, None),
        ticket(2, Category::Started, 4, None),
        ticket(3, Category::Started, 1, None),
    ];
    Filter {
        sort: Some("priority".into()),
        ..Default::default()
    }
    .sort(&mut l);
    assert_eq!(l.iter().map(|t| t.id).collect::<Vec<_>>(), [3, 2, 1]);
}

#[test]
fn overdue_is_open_and_past() {
    let f = Filter {
        due: Some("overdue".into()),
        ..Default::default()
    };
    let mut t = ticket(1, Category::Started, 0, None);
    t.due = Some("2026-10-20".into());
    assert!(f.matches(&t, "LOS", &cx()));
    t.state.category = Category::Done;
    assert!(!f.matches(&t, "LOS", &cx()));
}

#[test]
fn a_saved_view_keeps_its_words_as_q() {
    let kept = r#"{"q":"disk","label":["bug"]}"#;
    let f: Filter = serde_json::from_str(kept).unwrap();
    assert_eq!(f.words.as_deref(), Some("disk"));
    let written = serde_json::to_value(&f).unwrap();
    assert_eq!(written["q"], "disk");
    assert_eq!(written.get("words"), None);
    let asked: FilterQuery = serde_json::from_str(r#"{"q":" "}"#).unwrap();
    assert_eq!(asked.into_filter().unwrap().words, None);
}
