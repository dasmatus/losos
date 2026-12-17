//! The Overview's desk (`pages::desk`) without a script: the greeting, its
//! question and the cards, and the quick message as a plain form.

use super::*;

#[test]
fn the_desk_draws_its_cards_without_a_script() {
    let mut f = Fake::owner();
    let page = html(&get(&mut f, "/api/basic/", "/api/basic/"));
    no_script(&page);
    assert!(page.contains("data-testid=\"overview-greeting\""));
    assert!(page.contains("data-testid=\"overview-question\""));
    assert!(page.contains("href=\"/cloud/recent\""));
    assert!(page.contains("data-desk=\"repos\""));
    assert!(page.contains("data-desk=\"boards\""));
    // Chat is not on this box for them: no quick message.
    assert!(!page.contains("data-desk=\"message\""));
}

#[test]
fn the_quick_message_opens_chat_with_the_text() {
    let mut f = Fake::owner();
    f.set("/api/me", json!({"name": "matus", "displayName": "Matus", "admin": true, "standalone": true, "sections": [], "shared": ["chat"]}));
    f.set(
        "/api/chat/people",
        json!({"people": [
            {"userId": "@matus:box", "displayName": "Matus"},
            {"userId": "@eva:box", "displayName": "Eva"}
        ]}),
    );
    let page = html(&get(&mut f, "/api/basic/", "/api/basic/"));
    no_script(&page);
    let form = &page[page.find("data-desk=\"message\"").unwrap()..];
    assert!(form.contains("action=\"/chat/\""));
    assert!(form.contains("value=\"@eva:box\""));
    assert!(
        !form.contains("value=\"@matus:box\""),
        "the person can write to themselves"
    );
    assert!(form.contains("name=\"text\""));
}
