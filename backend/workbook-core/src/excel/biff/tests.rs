use super::{Biff, Budget};
use alloc::vec::Vec;

/// A BIFF8 record: its id, its length and its data.
fn record(id: u16, data: &[u8]) -> Vec<u8> {
    let length = u16::try_from(data.len()).unwrap();
    [&id.to_le_bytes(), &length.to_le_bytes(), data].concat()
}

#[test]
fn an_xls_shared_string_is_charged_each_time() {
    let text = [&[1, 0, 0, 0, 10, 0, 0][..], b"0123456789"].concat();
    let stream = [
        record(0x0809, &[0, 6, 0x10, 0]),
        record(0x00FC, &text),
        record(0x00FD, &[0; 10]),
        record(0x00FD, &[0, 0, 1, 0, 0, 0, 0, 0, 0, 0]),
    ]
    .concat();
    let read = |cells, text| {
        let mut budget = Budget {
            cells,
            text,
            ..Budget::default()
        };
        Biff::parse(&stream, &mut budget).map(|sheets| sheets[0].headers.clone())
    };
    assert_eq!(read(2, 20).unwrap(), ["0123456789", "0123456789"]);
    assert!(read(2, 19).unwrap_err().contains("too much text"));
    assert!(read(1, 20).unwrap_err().contains("too many cells"));
}
