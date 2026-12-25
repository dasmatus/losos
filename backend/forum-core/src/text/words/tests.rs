use super::*;

/// The error's text, or nothing when the check passed.
fn refusal<Checked>(result: Result<Checked>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}

#[test]
fn a_title_is_one_short_line() {
    assert_eq!(Words::title("  Hello "), Ok("Hello".to_string()));
    assert_eq!(refusal(Words::title("  ")), "a title is needed");
    assert_eq!(refusal(Words::title("a\nb")), "a title is one line");
    assert_eq!(
        Words::title(&"č".repeat(200)).map(|text| text.len()),
        Ok(400)
    );
    assert_eq!(
        refusal(Words::title(&"č".repeat(201))),
        "a title is at most 200 characters"
    );
}

#[test]
fn a_text_has_something_in_it_and_an_end() {
    assert_eq!(Words::body(" hi\n", 2), Ok("hi"));
    assert_eq!(refusal(Words::body(" \n", 9)), "the text is empty");
    assert_eq!(refusal(Words::body("abc", 2)), "the text is over 2 bytes");
}

#[test]
fn a_summary_may_have_lines_and_a_reference_may_not() {
    assert_eq!(Words::summary(" a\nb "), Ok("a\nb"));
    assert_eq!(Words::summary(""), Ok(""));
    assert!(Words::summary("a\tb").is_err());
    assert!(Words::summary(&"x".repeat(501)).is_err());
    assert_eq!(Words::reference("blog:eva/hello"), Ok(()));
    for bad in ["", "a\nb", &"x".repeat(301)] {
        assert_eq!(
            refusal(Words::reference(bad)),
            "ref is one line of at most 300 bytes"
        );
    }
}

#[test]
fn a_new_category_is_checked_in_order() {
    let check = |slug, name, about, kind| refusal(NewCategory::check(slug, name, about, kind));
    assert!(check("Bad", "", "", "x").starts_with("a short name"));
    assert!(check("ok", "", "", "x").starts_with("a category holds"));
    assert_eq!(check("ok", "", "", "topics"), "a title is needed");
    assert!(check("ok", "Ok", &"x".repeat(501), "channel").starts_with("a description"));
    let good = NewCategory::check("ok", " Ok ", " about ", "channel").unwrap();
    assert_eq!((good.name.as_str(), good.description), ("Ok", "about"));
}
