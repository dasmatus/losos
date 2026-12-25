use super::Comment;
use serde_json::json;

fn comment() -> Comment {
    Comment {
        file_id: 42,
        name: "Notes.paper".into(),
        anchor: "c-01a2b3".into(),
        quote: "The exact sentence".into(),
        text: "Say <who> here".into(),
        author: "Eva".into(),
    }
}

#[test]
fn a_comment_links_to_its_mark_in_the_document() {
    let comment = comment();
    assert_eq!(comment.fragment(), "comment-c-01a2b3");
    let link = comment.permalink("https://box.example");
    assert_eq!(link, "https://box.example/cloud/office/42#comment-c-01a2b3");
    let event = comment.event(&link);
    assert_eq!(event["fileId"], json!(42));
    assert_eq!(event["anchor"], json!("c-01a2b3"));
    assert_eq!(event["quote"], json!("The exact sentence"));
    assert_eq!(event["text"], json!("Say <who> here"));
    assert_eq!(event["msgtype"], json!("m.notice"));
    assert_eq!(
        event["body"],
        json!("Eva on “The exact sentence”: Say <who> here")
    );
    let html = event["formatted_body"].as_str().unwrap_or_default();
    assert!(html.contains("Say &lt;who&gt; here"), "{html}");
}

#[test]
fn a_fragment_with_spaces_and_a_slash_is_encoded() {
    assert_eq!(Comment::encode("comment-a b/c"), "comment-a%20b%2Fc");
}

#[test]
fn a_comment_needs_words_and_a_plain_mark() {
    assert!(comment().complete());
    let empty = Comment {
        text: "  ".into(),
        ..comment()
    };
    assert!(!empty.complete());
    let odd = Comment {
        anchor: "../42".into(),
        ..comment()
    };
    assert!(!odd.complete());
}

#[test]
fn the_page_cannot_name_the_document_and_the_author_falls_back() {
    let sent = json!({"fileId": 7, "name": "Fake", "anchor": "a", "quote": "q", "text": "t"});
    let mut c: Comment = serde_json::from_value(sent).expect("reads");
    assert_eq!(c.name, "");
    c.sign(" ", "eva");
    assert_eq!(c.author, "eva");
    c.author = String::new();
    c.sign("Eva K", "eva");
    assert_eq!(c.author, "Eva K");
}
