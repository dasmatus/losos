use super::*;

fn read(path: &Path, _size: u64) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    (!text.is_empty()).then_some(text)
}

fn terms(q: &str) -> Vec<String> {
    crate::textsearch::Marks::terms(q)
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

    let mut index = Index::open(&dir.path().join("index.db")).unwrap();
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
    // Marks typed by the owner are no query language.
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
    let db = dir.path().join("index.db");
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
    let db = dir.path().join("index.db");
    assert!(Index::open_existing(&db).unwrap().is_none());
    let index = Index::open(&db).unwrap();
    assert!(index.search(&terms("x"), 5).unwrap().partial);
}

/// The nearer a file is to being about the word, the higher it stands.
#[test]
fn the_file_that_says_it_most_comes_first() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    let filler = "other words ".repeat(50);
    std::fs::write(files.join("long.txt"), format!("invoice {filler}")).unwrap();
    std::fs::write(files.join("often.txt"), "invoice invoices invoice").unwrap();
    std::fs::write(files.join("short.txt"), "one invoice here").unwrap();
    for other in 0..5 {
        std::fs::write(files.join(format!("{other}.txt")), "something else").unwrap();
    }
    let mut index = Index::open(&dir.path().join("index.db")).unwrap();
    index.sync(&files, &read).unwrap();
    let order = |index: &Index| -> Vec<String> {
        let hits = index.search(&terms("invoi"), 10).unwrap().hits;
        hits.into_iter().map(|hit| hit.path).collect()
    };
    assert_eq!(order(&index), ["often.txt", "short.txt", "long.txt"]);
    assert_eq!(index.search(&terms("invoi"), 1).unwrap().hits.len(), 1);

    std::fs::write(files.join("often.txt"), "nothing now").unwrap();
    index.sync(&files, &read).unwrap();
    assert_eq!(order(&index), ["short.txt", "long.txt"]);
}

#[test]
fn a_word_with_a_mark_inside_needs_its_parts_in_a_row() {
    let dir = assert_fs::TempDir::new().unwrap();
    let files = dir.path().join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("apart.txt"), "tax tax is due due").unwrap();
    std::fs::write(files.join("row.txt"), "the e-mail says tax_due_date").unwrap();
    let mut index = Index::open(&dir.path().join("index.db")).unwrap();
    index.sync(&files, &read).unwrap();
    for typed in ["tax_due", "tax-du", "E-Mail"] {
        let hits = index.search(&terms(typed), 10).unwrap().hits;
        assert_eq!(hits.len(), 1, "{typed}");
        assert_eq!(hits[0].path, "row.txt", "{typed}");
    }
}

/// Each `&` below is followed by letters of two and three bytes, so twelve
/// bytes on is the middle of one for some of them.
#[test]
fn an_ampersand_before_other_letters_does_not_stop_the_pass() {
    let dir = assert_fs::TempDir::new().unwrap();
    let odd = "<p>&žžžžžžžž &ažžžžžžžž &€€€€€€ &a€€€€€€ &#x17e; konto</p>";
    std::fs::write(dir.path().join("a.html"), odd).unwrap();
    std::fs::write(dir.path().join("b.txt"), "second").unwrap();
    let mut index = Index::open(&dir.path().join("index.db")).unwrap();
    let read = |path: &Path, size: u64| crate::textsearch::extract::extract(path, size, None);
    index.sync(dir.path(), &read).unwrap();
    for (word, path) in [("konto", "a.html"), ("ž", "a.html"), ("second", "b.txt")] {
        let hits = index.search(&terms(word), 10).unwrap().hits;
        assert_eq!(hits[0].path, path, "{word}");
    }
}

mod upkeep;
