use super::*;

use crate::i18n::Locale;

pub(super) fn m() -> Messages {
    Messages::from_pairs(Locale::En, &[])
}

#[test]
pub(super) fn visitors_read_but_get_no_forms() {
    let c = Context {
        sign_in: Some("/auth/".into()),
        ..Context::default()
    };
    let t = TopicView {
        id: 3,
        title: "Hi <b>".into(),
        category: "general".into(),
        ..TopicView::default()
    };
    let posts = [PostView {
        id: 9,
        author: "eva".into(),
        author_label: "Eva".into(),
        html: "<p>x</p>".into(),
        ..PostView::default()
    }];
    let html = Views::topic(&m(), &c, &t, &posts, 0, false).into_string();
    assert!(html.contains("Hi &lt;b&gt;"), "titles are text");
    assert!(html.contains("<p>x</p>"), "bodies are the sanitized HTML");
    assert!(!html.contains("<form"), "{html}");
    assert!(html.contains("data-forum-sign-in"));
}

#[test]
pub(super) fn the_author_and_admins_get_their_tools() {
    let t = TopicView {
        id: 3,
        ..TopicView::default()
    };
    let posts = [PostView {
        id: 9,
        author: "eva".into(),
        ..PostView::default()
    }];
    let eva = Context {
        viewer: Viewer {
            name: Some("eva".into()),
            admin: false,
        },
        ..Context::default()
    };
    let html = Views::topic(&m(), &eva, &t, &posts, 0, false).into_string();
    assert!(html.contains("/forum/t/3/posts/9/edit") && html.contains("/forum/t/3/replies"));
    assert!(!html.contains("data-forum-moderate"));
    let admin = Context {
        viewer: Viewer {
            name: Some("jan".into()),
            admin: true,
        },
        ..Context::default()
    };
    let html = Views::topic(&m(), &admin, &t, &posts, 0, false).into_string();
    assert!(html.contains("data-forum-moderate") && html.contains("/forum/t/3/posts/9/delete"));
    assert!(
        !html.contains("/posts/9/edit"),
        "admins remove, they do not rewrite"
    );
}

#[test]
pub(super) fn a_closed_gate_takes_the_forms_away() {
    let c = Context {
        viewer: Viewer {
            name: Some("eva".into()),
            admin: true,
        },
        closed: Some("needs an edge"),
        ..Context::default()
    };
    let cat = CategoryView {
        slug: "lounge".into(),
        kind: "channel".into(),
        ..CategoryView::default()
    };
    let html = Views::channel(&m(), &c, &cat, &[]).into_string();
    assert!(
        html.contains("needs an edge") && !html.contains("<form"),
        "{html}"
    );
}
