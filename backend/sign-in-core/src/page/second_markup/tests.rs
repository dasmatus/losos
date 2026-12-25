use super::{SecondNotice, SecondPage};

#[test]
fn shows_what_the_person_has() {
    let both = SecondPage {
        host: "box.local".into(),
        target: Some("/cloud/\"x".into()),
        name: "<eva>".into(),
        app: true,
        passkeys: true,
        notice: Some(SecondNotice::Refused),
    }
    .render();
    assert!(both.contains("action=\"/auth/second\""));
    assert!(both.contains("data-passkey=\"second\""));
    assert!(both.contains("&lt;eva&gt;") && !both.contains("<eva>"));
    assert!(both.contains("value=\"/cloud/&quot;x\""));
    assert!(!both.contains("<script>"));
    let none = SecondPage::default().render();
    assert!(!none.contains("/auth/second") && !none.contains("data-passkey="));
    assert!(none.contains("Ask an administrator"));
}
