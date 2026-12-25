//! What the tables hold after files change, go, or the tables themselves do.

use super::super::segment::Writer;
use super::*;

fn rows(index: &Index, table: &str) -> i64 {
    let count = format!("SELECT count(*) FROM {table}");
    index
        .tables
        .query_row(&count, [], |row| row.get(0))
        .unwrap()
}

/// Changing and removing files must leave no word behind for good.
#[test]
fn nothing_is_left_of_a_file_that_is_gone() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    let path = dir.path().join("index.db");
    let mut index = Index::open(&path).unwrap();
    for round in 0..3 {
        for file in 0..40 {
            let text = format!("round{round} file{file} shared shared");
            std::fs::write(files.join(format!("{file}.txt")), text.repeat(round + 1)).unwrap();
        }
        index.sync(&files, &read).unwrap();
    }
    std::fs::remove_dir_all(&files).unwrap();
    std::fs::create_dir_all(&files).unwrap();
    assert_eq!(index.sync(&files, &read).unwrap().removed, 40);
    for table in ["files", "texts", "segment", "block"] {
        assert_eq!(rows(&index, table), 0, "{table}");
    }
    index.tables.check(&path).unwrap();
}

#[test]
fn an_index_of_another_version_is_made_again() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("a.txt"), "alpha").unwrap();
    let path = dir.path().join("index.db");
    Index::open(&path).unwrap().sync(&files, &read).unwrap();
    let old = Index::open(&path).unwrap();
    old.tables.pragma_update("user_version", 1_i64).unwrap();
    drop(old);
    assert!(Index::open_existing(&path).unwrap().is_none());
    let mut index = Index::open(&path).unwrap();
    assert!(index.search(&terms("alpha"), 5).unwrap().partial);
    assert_eq!(index.sync(&files, &read).unwrap().read, 1);
    assert_eq!(index.search(&terms("alpha"), 5).unwrap().hits.len(), 1);
}

/// A file is its own batch when it is large, so here each makes a segment.
#[test]
fn merged_segments_answer_like_the_files() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    // Enough words for a passage, so that a search does not read the rest.
    let filler = "x ".repeat(20) + "- ".repeat(1 << 20).as_str();
    for file in 0..20 {
        let text = format!("common only{file} {filler}");
        std::fs::write(files.join(format!("{file}.txt")), text).unwrap();
    }
    let path = dir.path().join("index.db");
    let mut index = Index::open(&path).unwrap();
    index.sync(&files, &read).unwrap();
    // Two merges of eight, and four that wait for more.
    assert_eq!(rows(&index, "segment"), 6);
    assert_eq!(rows(&index, "block"), 6);
    let found = |index: &Index, word: &str| index.search(&terms(word), 50).unwrap().hits.len();
    assert_eq!(found(&index, "comm"), 20);
    assert_eq!(found(&index, "only1"), 11);
    assert_eq!(found(&index, "only19"), 1);

    for file in 0..10 {
        std::fs::remove_file(files.join(format!("{file}.txt"))).unwrap();
    }
    index.sync(&files, &read).unwrap();
    assert_eq!(rows(&index, "segment"), 1, "all written anew");
    assert_eq!(found(&index, "comm"), 10);
    assert_eq!(found(&index, "only3"), 0);
    index.tables.check(&path).unwrap();
}

#[test]
fn a_merge_that_was_cut_short_is_swept_up() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("a.txt"), "alpha").unwrap();
    let path = dir.path().join("index.db");
    let mut index = Index::open(&path).unwrap();
    index.sync(&files, &read).unwrap();
    let mut half = Writer::new(&index.tables, 1).unwrap();
    for word in 0..20_000 {
        half.add(&format!("alpha{word:05}"), &[(1, 1)]);
    }
    half.save(&index.tables).unwrap();
    assert!(rows(&index, "block") > 2);
    assert_eq!(index.search(&terms("alpha"), 5).unwrap().hits.len(), 1);
    index.sync(&files, &read).unwrap();
    assert_eq!(rows(&index, "segment"), 1);
    assert_eq!(rows(&index, "block"), 1);
}
