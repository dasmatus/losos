use super::*;

fn asks(server: &str, token: &str) -> NewSession {
    NewSession {
        access_token: token.into(),
        matrix_server_name: server.into(),
        display_name: format!("  {}  ", "é".repeat(80)),
    }
}

#[test]
fn only_another_boxs_server_is_asked() {
    let own = Some("mattbox.local");
    let server = |name: &str, token: &str| asks(name, token).server(own);
    assert_eq!(
        server(" KitchenBox.local ", "t"),
        Ok("kitchenbox.local".into())
    );
    assert_eq!(
        server("MattBox.local", "t"),
        Err(Refusal::bad(
            "That is this box's own chat server: sign in here instead."
        ))
    );
    assert_eq!(
        server("a/b", "t"),
        Err(Refusal::bad("That is not a chat server's name."))
    );
    let missing = Err(Refusal::bad("The token is missing."));
    assert_eq!(server("kitchenbox.local", ""), missing);
    assert_eq!(server("kitchenbox.local", &"t".repeat(513)), missing);
}

#[test]
fn a_shown_name_is_trimmed_and_short() {
    assert_eq!(asks("a", "t").shown_name(), "é".repeat(64));
    assert_eq!(NewSession::not_vouched("a").status(), 401);
}
