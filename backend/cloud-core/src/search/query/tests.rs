use super::super::value::Row;
use super::*;
use std::borrow::ToOwned;
use std::vec;

impl Searched for Row<'_> {
    fn row(&self) -> Row<'_> {
        *self
    }
}

fn row(name: &'static str, kind: &'static str, mtime: i64) -> Row<'static> {
    Row::build()
        .id(mtime)
        .name(name)
        .parent(Some("Photos"))
        .mime(kind)
        .dir(false)
        .size(10)
        .mtime(mtime)
        .favorite(false)
        .done()
}

fn holding(local: &str, children: Vec<Element>) -> Element {
    let mut element = Element::new(Namespace::Dav.name(local));
    element.set_children(children);
    element
}

fn text(local: &str, text: &str) -> Element {
    let mut element = holding(local, Vec::new());
    element.set_text(text.into());
    element
}

fn condition(operator: &str, property: &str, literal: &str) -> Element {
    holding(
        operator,
        vec![
            holding("prop", vec![holding(property, Vec::new())]),
            text("literal", literal),
        ],
    )
}

fn media(href: &str) -> Element {
    let kinds = holding(
        "or",
        vec![
            condition("like", "getcontenttype", "image/%"),
            condition("like", "getcontenttype", "video/%"),
        ],
    );
    let newer = condition("gt", "getlastmodified", "100");
    let by_date = holding("prop", vec![holding("getlastmodified", Vec::new())]);
    let order = holding("order", vec![by_date, holding("descending", Vec::new())]);
    let basic = vec![
        holding("from", vec![holding("scope", vec![text("href", href)])]),
        holding("where", vec![holding("and", vec![kinds, newer])]),
        holding("orderby", vec![order]),
        holding("limit", vec![text("nresults", "2")]),
    ];
    holding("searchrequest", vec![holding("basicsearch", basic)])
}

fn read(href: &str) -> Result<Query, String> {
    Query::read(&media(href), "alice", |path| {
        (path != "..").then(|| path.to_owned())
    })
}

#[test]
fn media_come_newest_first_up_to_the_limit() {
    let query = read("/files/alice").unwrap();
    let hits = query.run(
        vec![
            row("a.jpg", "image/jpeg", 300),
            row("b.mp4", "video/mp4", 400),
            row("old.jpg", "image/jpeg", 50),
            row("c.txt", "text/plain", 500),
            row("d.png", "image/png", 200),
        ],
        |_| None,
    );
    let names: Vec<&str> = hits.iter().map(Row::name).collect();
    assert_eq!(names, ["b.mp4", "a.jpg"]);
}

#[test]
fn a_scope_is_a_folder_of_ones_own() {
    assert_eq!(read("/files/alice/a%20b").unwrap().scope, "a b");
    assert_eq!(read("/files/bob").unwrap_err(), "not your files");
    assert_eq!(read("/files/alice/..").unwrap_err(), "bad scope");
    assert_eq!(read("/x").unwrap_err(), "the scope is not a files path");
}

#[test]
fn depth_one_stays_in_the_folder_itself() {
    let mut query = read("/files/alice/Photos").unwrap();
    query.depth_one = true;
    query.cond = None;
    let mut below = row("e.jpg", "image/jpeg", 600);
    below.set_parent(Some("Photos/2026"));
    let hits = query.run(vec![below, row("a.jpg", "image/jpeg", 300)], |_| None);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name(), "a.jpg");
}
