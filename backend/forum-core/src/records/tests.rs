use super::*;

#[test]
fn only_a_channel_is_a_channel() {
    let mut category = Category {
        id: 1,
        slug: "lounge".into(),
        name: "Lounge".into(),
        description: String::new(),
        kind: "channel".into(),
        position: 0,
        topics: 0,
        posts: 0,
        last: None,
    };
    assert!(category.is_channel());
    category.kind = "topics".into();
    assert!(!category.is_channel());
}

#[test]
fn a_blog_is_its_writers_alone() {
    let admin = Person {
        name: "matus".into(),
        admin: true,
    };
    assert!(admin.owns_blog("matus"));
    assert!(!admin.owns_blog("eva"));
}
