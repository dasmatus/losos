use super::{Screen, Waiting};

#[test]
fn the_question_names_the_client_and_escapes_it() {
    let page = Screen::Ask(
        Waiting::build()
            .client_name("<b>LosOS terminal</b>".into())
            .user_code("BCDFGHJK".into())
            .scope("openid offline_access".into())
            .done(),
    )
    .render("box.local");
    assert!(page.contains("&lt;b&gt;LosOS terminal"));
    assert!(page.contains("BCDF-GHJK"));
    assert!(page.contains("value=\"approve\"") && page.contains("value=\"deny\""));
    assert!(!page.contains("<script") && !page.contains("style="));
}
