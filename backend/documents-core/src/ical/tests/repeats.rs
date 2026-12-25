//! Occurrences of the events that repeat.

use super::*;

#[test]
fn a_weekly_lesson_repeats_on_its_days_and_skips_its_exdates() {
    let e = one(&vevent(&[
        "UID:t1",
        "DTSTART;TZID=Europe/Bratislava:20260907T080000",
        "DTEND;TZID=Europe/Bratislava:20260907T084500",
        "RRULE:FREQ=WEEKLY;BYDAY=MO,WE;UNTIL=20261216T230000Z",
        "EXDATE;TZID=Europe/Bratislava:20261028T080000",
        "SUMMARY:Spanish",
    ]));
    let list = e.starts(day(2026, 10, 19), day(2026, 11, 2), &[], 100);
    let shown: Vec<String> = list.iter().map(|t| local(*t)).collect();
    assert_eq!(
        shown,
        vec![
            "2026-10-19T08:00:00",
            "2026-10-21T08:00:00",
            "2026-10-26T08:00:00"
        ]
    );
    // The last one is the Wednesday the UNTIL names; nothing after.
    let end = e.starts(day(2026, 12, 1), day(2027, 2, 1), &[], 100);
    assert_eq!(local(*end.last().unwrap()), "2026-12-16T08:00:00");
    // An overridden instance is left to its own event.
    let skip = e.starts(
        day(2026, 10, 19),
        day(2026, 10, 20),
        &[at(2026, 10, 19, 8, 0)],
        10,
    );
    assert_eq!(skip, [] as [i64; 0]);
}

#[test]
fn yearly_and_monthly_deadlines_land_on_their_days() {
    // The tax return, every 31 March, all day.
    let tax = one(&vevent(&[
        "UID:tax",
        "DTSTART;VALUE=DATE:20260331",
        "RRULE:FREQ=YEARLY",
        "SUMMARY:Income tax return",
    ]));
    let list = tax.starts(day(2026, 1, 1), day(2029, 1, 1), &[], 10);
    assert_eq!(
        list,
        vec![day(2026, 3, 31), day(2027, 3, 31), day(2028, 3, 31)]
    );
    // VAT, the 25th of every month, three times.
    let vat = one(&vevent(&[
        "UID:vat",
        "DTSTART;VALUE=DATE:20261025",
        "RRULE:FREQ=MONTHLY;BYMONTHDAY=25;COUNT=3",
        "SUMMARY:VAT return",
    ]));
    let list = vat.starts(day(2026, 1, 1), day(2028, 1, 1), &[], 10);
    assert_eq!(
        list,
        vec![day(2026, 10, 25), day(2026, 11, 25), day(2026, 12, 25)]
    );
    // The last working day of each month.
    let payroll = one(&vevent(&[
        "UID:last",
        "DTSTART:20261030T090000",
        "RRULE:FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
        "SUMMARY:Payroll",
    ]));
    let list = payroll.starts(day(2026, 10, 1), day(2027, 2, 1), &[], 10);
    let shown: Vec<String> = list.iter().map(|t| local(*t)).collect();
    assert_eq!(
        shown,
        vec![
            "2026-10-30T09:00:00",
            "2026-11-30T09:00:00",
            "2026-12-31T09:00:00",
            "2027-01-29T09:00:00"
        ]
    );
    // The second Tuesday, and 29 February only in leap years.
    let second = one(&vevent(&[
        "UID:s",
        "DTSTART:20261013T180000",
        "RRULE:FREQ=MONTHLY;BYDAY=2TU",
    ]));
    let list = second.starts(day(2026, 11, 1), day(2026, 12, 1), &[], 10);
    assert_eq!(list, vec![at(2026, 11, 10, 18, 0)]);
    let leap = one(&vevent(&[
        "UID:l",
        "DTSTART;VALUE=DATE:20240229",
        "RRULE:FREQ=YEARLY",
    ]));
    let list = leap.starts(day(2025, 1, 1), day(2029, 1, 1), &[], 10);
    assert_eq!(list, vec![day(2028, 2, 29)]);
}

#[test]
fn a_daily_repeat_from_long_ago_starts_near_the_window() {
    let e = one(&vevent(&[
        "UID:old",
        "DTSTART:20000103T070000Z",
        "RRULE:FREQ=DAILY;INTERVAL=2",
    ]));
    let list = e.starts(day(2026, 10, 20), day(2026, 10, 26), &[], 10);
    assert!(!list.is_empty() && list.len() <= 3, "{list:?}");
    // Every other day from 2000-01-03 lands on even day gaps.
    for t in &list {
        assert_eq!((t / 86_400 - Civil::new(2000, 1, 3).days()) % 2, 0);
    }
    // A count is walked from the start.
    let counted = one(&vevent(&[
        "UID:c",
        "DTSTART:20000103T070000Z",
        "RRULE:FREQ=DAILY;COUNT=5",
    ]));
    assert_eq!(
        counted
            .starts(day(2026, 1, 1), day(2027, 1, 1), &[], 10)
            .len(),
        0
    );
    assert_eq!(
        counted
            .starts(day(2000, 1, 1), day(2000, 2, 1), &[], 10)
            .len(),
        5
    );
}
