use super::*;

fn read(path: &Path, _size: u64) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    (!text.is_empty()).then_some(text)
}

fn terms(q: &str) -> Vec<String> {
    crate::textsearch::terms(q)
}

#[test]
fn finds_words_by_prefix_without_accents() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(files.join("Documents")).unwrap();
    std::fs::write(
        files.join("Documents/tax.txt"),
        "Daňové priznanie for 2025\nnothing else",
    )
    .unwrap();
    std::fs::write(files.join("notes.md"), "shopping list: milk").unwrap();
    std::fs::write(files.join("empty.txt"), "").unwrap();

    let mut index = Index::open(&dir.path().join("index.sqlite")).unwrap();
    let stats = index.sync(&files, &read).unwrap();
    assert_eq!(
        stats,
        Stats {
            seen: 3,
            read: 3,
            with_text: 2,
            removed: 0
        }
    );

    let answer = index.search(&terms("danove prizn"), 10).unwrap();
    assert!(!answer.partial);
    assert_eq!(answer.hits.len(), 1);
    assert_eq!(answer.hits[0].path, "Documents/tax.txt");
    assert_eq!(answer.hits[0].snippet[1], "Daňové");
    assert_eq!(
        index.search(&terms("milk tax"), 10).unwrap().hits,
        [] as [CloudHit; 0]
    );
    // FTS5 syntax typed by the owner is just text.
    assert_eq!(
        index.search(&terms("milk\" OR \"x"), 10).unwrap().hits,
        [] as [CloudHit; 0]
    );
    assert_eq!(index.search(&terms("NEAR(milk"), 10).unwrap().hits.len(), 0);
}

#[test]
fn a_second_pass_reads_only_what_changed() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("a.txt"), "alpha").unwrap();
    std::fs::write(files.join("b.txt"), "bravo").unwrap();
    let db = dir.path().join("index.sqlite");
    let mut index = Index::open(&db).unwrap();
    index.sync(&files, &read).unwrap();

    std::fs::write(files.join("b.txt"), "bravo charlie").unwrap();
    std::fs::remove_file(files.join("a.txt")).unwrap();
    std::fs::write(files.join("c.txt"), "delta").unwrap();
    let stats = index.sync(&files, &read).unwrap();
    assert_eq!(
        stats,
        Stats {
            seen: 2,
            read: 2,
            with_text: 2,
            removed: 1
        }
    );
    assert_eq!(
        index.search(&terms("alpha"), 10).unwrap().hits,
        [] as [CloudHit; 0]
    );
    assert_eq!(
        index.search(&terms("charl"), 10).unwrap().hits[0].path,
        "b.txt"
    );

    let stats = index.sync(&files, &read).unwrap();
    assert_eq!(stats.read, 0, "nothing changed, nothing read");

    // A search opens the same file on its own.
    let reader = Index::open_existing(&db).unwrap().unwrap();
    assert_eq!(
        reader.search(&terms("delta"), 10).unwrap().hits[0].path,
        "c.txt"
    );
}

#[test]
fn no_index_yet_is_none_and_a_first_pass_in_progress_is_partial() {
    let dir = assert_fs::TempDir::new().unwrap();
    let db = dir.path().join("index.sqlite");
    assert!(Index::open_existing(&db).unwrap().is_none());
    let index = Index::open(&db).unwrap();
    assert!(index.search(&terms("x"), 5).unwrap().partial);
}

#[test]
fn fts_queries_quote_every_term() {
    assert_eq!(
        fts_query(&terms("tax \"2025\"")).as_deref(),
        Some("\"tax\"* AND \"\"\"2025\"\"\"*")
    );
    assert_eq!(fts_query(&[]), None);
}

/// Each `&` below is followed by letters of two and three bytes, so twelve
/// bytes on is the middle of one for some of them.
#[test]
fn an_ampersand_before_other_letters_does_not_stop_the_pass() {
    let dir = assert_fs::TempDir::new().unwrap();
    let odd = "<p>&žžžžžžžž &ažžžžžžžž &€€€€€€ &a€€€€€€ &#x17e; konto</p>";
    std::fs::write(dir.path().join("a.html"), odd).unwrap();
    std::fs::write(dir.path().join("b.txt"), "second").unwrap();
    let mut index = Index::open(&dir.path().join("index.sqlite")).unwrap();
    let read = |path: &Path, size: u64| crate::textsearch::extract::extract(path, size, None);
    index.sync(dir.path(), &read).unwrap();
    for (word, path) in [("konto", "a.html"), ("ž", "a.html"), ("second", "b.txt")] {
        let hits = index.search(&terms(word), 10).unwrap().hits;
        assert_eq!(hits[0].path, path, "{word}");
    }
}
