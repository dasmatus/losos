use super::*;

fn tables() -> Connection {
    let tables = Connection::open_in_memory().unwrap();
    tables
        .execute_batch(
            "CREATE TABLE segment (id INTEGER PRIMARY KEY, level, ready, files, blocks);
             CREATE TABLE block (id INTEGER PRIMARY KEY, first, entries);",
        )
        .unwrap();
    tables
}

fn first_from(tables: &Connection, segment: Segment, word: &str) -> Option<String> {
    let mut reader = Reader::from(tables, segment, word).unwrap();
    while let Some(entry) = reader.advance(tables).unwrap() {
        if entry.word() >= word {
            return Some(entry.into_parts().0);
        }
    }
    None
}

#[test]
fn a_reader_starts_at_any_word_of_many_blocks() {
    let tables = tables();
    let mut writer = Writer::new(&tables, 0).unwrap();
    // One word that alone fills several blocks, between many small ones.
    let everywhere: Vec<Place> = (0..100_000).map(|file| (file, 1)).collect();
    for word in 0..9000 {
        writer.add(&format!("b{word:04}"), &[(7, 1)]);
        if word == 4000 {
            writer.add("b4000x", &everywhere);
        }
    }
    writer.finish(&tables, 1).unwrap();
    let segment = Segment::all(&tables).unwrap()[0];
    assert!(segment.blocks() > 10);

    for word in 0..9000 {
        let word = format!("b{word:04}");
        assert_eq!(first_from(&tables, segment, &word), Some(word));
    }
    assert_eq!(first_from(&tables, segment, "a").unwrap(), "b0000");
    assert_eq!(first_from(&tables, segment, "b4000a").unwrap(), "b4000x");
    assert_eq!(first_from(&tables, segment, "c"), None);

    let mut reader = Reader::from(&tables, segment, "b4000x").unwrap();
    let mut places = Vec::new();
    while let Some(entry) = reader.advance(&tables).unwrap() {
        if entry.word() == "b4000x" {
            places.extend(entry.into_parts().1);
        }
    }
    assert_eq!(places, everywhere);
}
