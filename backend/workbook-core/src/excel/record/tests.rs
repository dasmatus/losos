use super::{BiffText, Record, Rk};
use serde_json::json;

#[test]
fn strings_come_in_one_and_two_bytes() {
    assert_eq!(BiffText::read(&[2, 0, 0, b'h', b'i'], 0).unwrap().0, "hi");
    let wide = BiffText::read(&[1, 0, 1, 0x7e, 0x01], 0).unwrap();
    assert_eq!(wide, ("ž".into(), 5));
    assert!(BiffText::read(&[9, 0, 0, b'h'], 0).is_err());
}

#[test]
fn packed_numbers_open() {
    assert_eq!(Rk::value(7 << 2 | 1), json!(7.0));
    assert_eq!(Rk::value(1234 << 2 | 3), json!(12.34));
    assert_eq!(Rk::value(0x3FF0_0000), json!(1.0));
}

#[test]
fn a_cut_record_is_refused() {
    assert_eq!(Record::all(&[1, 0, 1, 0, 9]).unwrap().len(), 1);
    assert!(Record::all(&[1, 0, 2, 0, 9]).is_err());
}
