use super::*;
use alloc::vec;

fn file(name: &str, content: &str) -> WidgetFile {
    WidgetFile {
        name: name.to_string(),
        content: content.to_string(),
    }
}

#[test]
fn a_widget_is_a_few_named_files() {
    let ok = |files: Vec<WidgetFile>| validate_files(&files).is_ok();
    assert!(ok(vec![file("index.html", "<p>")]));
    assert!(ok(vec![
        file("style.css", "p{}"),
        file("index.html", "<p>"),
        file("app.js", ""),
        file("logo-2_dark.svg", "<svg/>"),
        file("data.json", "{}"),
    ]));
    // No entry, an empty entry, a name used twice.
    assert!(!ok(vec![file("app.js", "1")]));
    assert!(!ok(vec![file("index.html", "  \n")]));
    assert!(!ok(vec![
        file("index.html", "<p>"),
        file("index.html", "<b>")
    ]));
    // Too many, too large together though each file is small.
    let many: Vec<WidgetFile> = core::iter::once(file("index.html", "<p>"))
        .chain((1..MAX_FILES).map(|i| file(&format!("f{i}.js"), "1")))
        .collect();
    assert!(ok(many.clone()));
    let mut one_more = many;
    one_more.push(file("last.js", "1"));
    assert!(!ok(one_more));
    let half = "x".repeat(MAX_WIDGET_BYTES / 2);
    assert!(!ok(vec![
        file("index.html", &half),
        file("a.css", &half),
        file("b.css", "x"),
    ]));

    for good in [
        "index.html",
        "a.js",
        "0.css",
        "my-tile_v2.min.js",
        "x.mjs",
        "notes.md",
    ] {
        assert!(is_file_name(good), "{good}");
    }
    for bad in [
        "", "index", ".css", "../a.js", "a/b.js", "a\\b.js", "App.js", "a.exe", "a.png", "-a.js",
        "a..b.js", "a b.js", "a.JS",
    ] {
        assert!(!is_file_name(bad), "{bad}");
    }
    assert!(is_file_name(&format!(
        "{}.js",
        "a".repeat(MAX_FILE_NAME_CHARS - 3)
    )));
    assert!(!is_file_name(&format!(
        "{}.js",
        "a".repeat(MAX_FILE_NAME_CHARS - 2)
    )));
}
