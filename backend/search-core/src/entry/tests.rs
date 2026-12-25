use super::*;
use alloc::string::ToString;
use alloc::vec;

#[test]
fn entries_come_back_as_they_were_written() {
    let entries = [
        (
            "a",
            vec![(1, 1), (127, 128), (128, 1), (u32::MAX, u32::MAX)],
        ),
        ("daň", vec![(300, 7)]),
    ];
    let mut bytes = Vec::new();
    for (word, places) in &entries {
        Entry::write(&mut bytes, word, places);
    }
    let cut = bytes[..bytes.len() - 1].to_vec();
    let mut read = Entries::of(bytes);
    for (word, places) in entries {
        let word = word.to_string();
        assert_eq!(read.advance().unwrap(), Some(Entry { word, places }));
    }
    assert_eq!(read.advance().unwrap(), None);

    let mut read = Entries::of(cut);
    assert!(read.advance().is_ok());
    assert!(read.advance().is_err());
}
