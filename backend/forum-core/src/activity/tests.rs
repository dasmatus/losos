use super::*;

#[test]
fn an_excerpt_is_one_line_with_an_end() {
    assert_eq!(Written::excerpt("Who  has\na rake?"), "Who has a rake?");
    let long = "word ".repeat(60);
    let cut = Written::excerpt(&long);
    assert!(cut.ends_with("word…"), "{cut}");
    assert!(cut.chars().count() <= 141);
}

#[test]
fn only_a_path_on_this_box_is_taken_from_a_topic() {
    let place = |url: Option<&str>| Place {
        id: 7,
        slug: "lounge".into(),
        url: url.map(Into::into),
    };
    assert_eq!(place(None).address("message", "eva"), "/forum/c/lounge");
    assert_eq!(place(None).address("article", "eva"), "/blog/eva/lounge");
    assert_eq!(place(None).address("topic", "eva"), "/forum/t/7");
    assert_eq!(
        place(Some("/blog/eva/hello")).address("reply", "ana"),
        "/blog/eva/hello"
    );
    for elsewhere in ["//evil.example/x", "https://evil.example/x"] {
        assert_eq!(place(Some(elsewhere)).address("reply", "ana"), "/forum/t/7");
    }
}
