use super::*;

#[test]
fn a_flag_is_one_or_off_or_not_sent() {
    let form = ModerateForm {
        pinned: Some("1".into()),
        locked: None,
    };
    assert_eq!(form.flags(), (Some(true), None));
    let form = ModerateForm {
        pinned: None,
        locked: Some("0".into()),
    };
    assert_eq!(form.flags(), (None, Some(false)));
}

#[test]
fn a_rewritten_post_keeps_its_address() {
    let mut form = ArticleForm {
        title: "x".into(),
        slug: " typed ".into(),
        summary: String::new(),
        body: "y".into(),
    };
    assert_eq!(form.wanted(Some("old".into())).as_deref(), Some("old"));
    assert_eq!(form.wanted(None).as_deref(), Some("typed"));
    form.slug = " ".into();
    assert_eq!(form.wanted(None), None);
}
