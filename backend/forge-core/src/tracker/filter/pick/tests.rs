use super::*;
use crate::tracker::records::Ticket;
use crate::tracker::sample::Sample;

fn cx() -> Context<'static> {
    Context {
        me: Some("eva"),
        today: "2026-10-22",
        cycles: &[],
    }
}

#[test]
fn a_list_is_filtered_sorted_and_cut() {
    let mut tickets: Vec<Ticket> = (1..=4).map(Sample::ticket).collect();
    tickets[3].set_project_id(2);
    let keys = [(1, "LOS".into()), (2, "GAR".into())].into();
    let filter = Filter {
        project: vec!["LOS".into()],
        limit: Some(2),
        ..Filter::default()
    };
    assert!(filter.covers("LOS") && !filter.covers("GAR"));
    assert!(Filter::default().covers("GAR"));
    let ids: Vec<i64> = filter
        .pick(tickets, &keys, &cx())
        .iter()
        .map(Ticket::id)
        .collect();
    assert_eq!(ids, [3, 2]);
}

#[test]
fn my_calendar_has_my_dated_issues() {
    let mut ticket = Sample::ticket(1);
    ticket.set_assignee(Some("eva".into()));
    assert!(!Filter::my_due().matches(&ticket, "", &cx()));
    ticket.set_due(Some("2026-11-01".into()));
    assert!(Filter::my_due().matches(&ticket, "", &cx()));
    ticket.set_assignee(None);
    assert!(!Filter::my_due().matches(&ticket, "", &cx()));
}
