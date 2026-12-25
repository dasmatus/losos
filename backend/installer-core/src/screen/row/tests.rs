use super::Row;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

#[test]
fn rows_encode_with_their_style_and_no_stray_separator() {
    let msgs = Row::messages(&[
        Row::Head("A".into()),
        Row::Gap,
        Row::Current("B|C".into()),
        Row::Plain("D".into()),
    ]);
    assert_eq!(msgs, vec!["losos:#A||>B/C| D".to_string()]);
}

#[test]
fn a_long_status_goes_in_parts_cut_on_character_boundaries() {
    let rows: Vec<Row> = (0..40).map(|_| Row::Plain("✓  step".into())).collect();
    let msgs = Row::messages(&rows);
    assert!(msgs.len() > 1);
    let (last, parts) = msgs.split_last().unwrap();
    assert!(last.starts_with("losos:"));
    let mut joined = String::new();
    for part in parts {
        let body = part.strip_prefix("losos+:").expect("a part");
        assert!(body.len() <= Row::part_bytes());
        joined.push_str(body);
    }
    joined.push_str(last.strip_prefix("losos:").unwrap());
    assert_eq!(
        joined,
        rows.iter().map(Row::encode).collect::<Vec<_>>().join("|")
    );
}
