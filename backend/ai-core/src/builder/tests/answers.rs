//! An answer in the shape asked for, and the widget it makes.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use losos_widget::{WidgetFile, MAX_FILES};

use super::Given;
use crate::builder::{Answer, Fault, Kind, Limit, Summary};

#[test]
fn an_answer_is_read_into_files_a_name_and_a_summary() {
    let a = Given::answer(
        "Here it is.\n```html\n<p id=a></p>\n<script>x();</script>\n```\nSummary: A  thing.\n",
        Kind::Widget,
    );
    assert_eq!(
        a.files,
        vec![WidgetFile::entry("<p id=a></p>\n<script>x();</script>")]
    );
    assert_eq!(a.summary.as_deref(), Some("A thing."));
    assert_eq!(a.name, None);

    let a = Given::answer(
        "```jsx\nfunction App() {}\n```\n**Name:** \"Shopping list\"\n**Summary:** A list.",
        Kind::App,
    );
    assert_eq!(
        a.files,
        vec![WidgetFile {
            name: Kind::App.source_file().into(),
            content: "function App() {}".into()
        }]
    );
    assert_eq!(a.name.as_deref(), Some("Shopping list"));
    assert_eq!(a.summary.as_deref(), Some("A list."));
}

#[test]
fn a_widget_is_what_the_box_would_keep_or_a_fault() {
    let file = |name: &str, content: &str| WidgetFile {
        name: name.into(),
        content: content.into(),
    };
    let answer = |files: Vec<WidgetFile>| Answer {
        files,
        name: None,
        summary: None,
    };
    let w = answer(vec![
        file("style.css", "a{}"),
        file("README.md", "dropped"),
        file("index.html", "<p></p>"),
    ])
    .widget()
    .unwrap();
    assert_eq!(
        w.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
        ["index.html", "style.css"]
    );
    assert_eq!(
        answer(vec![file("app.js", "1")]).widget(),
        Err(Fault::NoWidget)
    );
    assert_eq!(
        answer(vec![file("index.html", "  ")]).widget(),
        Err(Fault::NoWidget)
    );
    let many: Vec<WidgetFile> = core::iter::once(file("index.html", "x"))
        .chain((0..MAX_FILES).map(|i| file(&format!("f{i}.js"), "1")))
        .collect();
    assert_eq!(answer(many).widget(), Err(Fault::Unusable));
}

#[test]
fn a_summary_is_one_short_line() {
    assert_eq!(Summary::clean(" a\n\tb "), Some("a b".into()));
    assert_eq!(Summary::clean("  "), None);
    let long = Summary::clean(&"word ".repeat(400)).unwrap();
    assert_eq!(long.chars().count(), Limit::SummaryChars.value());
    assert!(long.ends_with('…'));
}
