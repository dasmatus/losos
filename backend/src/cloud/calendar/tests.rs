use super::*;

mod events;
mod sharing;

fn cloud() -> (tempfile::TempDir, Cloud) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::open(dir.path(), crate::cloud::Config::default()).unwrap();
    (dir, cloud)
}

fn fields(summary: &str, start: &str, end: &str) -> Fields {
    Fields::default()
        .with_summary(summary.into())
        .with_start(start.into())
        .with_end(end.into())
        .with_zone(Some("Europe/Bratislava".into()))
}

fn tax_feed() -> &'static str {
    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:Tax deadlines\r\nBEGIN:VEVENT\r\nUID:income@tax\r\nDTSTART;VALUE=DATE:20270331\r\nRRULE:FREQ=YEARLY\r\nSUMMARY:Income tax return\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:vat@tax\r\nDTSTART;VALUE=DATE:20261025\r\nRRULE:FREQ=MONTHLY;BYMONTHDAY=25\r\nSUMMARY:VAT return\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
}
