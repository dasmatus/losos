use crate::vcard::Contact;

#[test]
fn matrix_ids_from_every_spelling() {
    for s in [
        "@eva:box.local",
        "matrix:u/eva:box.local",
        "matrix:u/eva:box.local?action=chat",
        "https://matrix.to/#/@eva:box.local",
        "https://matrix.to/#/%40eva%3Abox.local",
    ] {
        assert_eq!(
            Contact::matrix_from_uri(s).as_deref(),
            Some("@eva:box.local"),
            "{s}"
        );
    }
    for s in [
        "eva:box.local",
        "@Eva:box",
        "@eva",
        "@:box",
        "xmpp:eva@box",
        "@eva:box local",
    ] {
        assert_eq!(Contact::matrix_from_uri(s), None, "{s}");
    }
}

#[test]
fn mesh_addresses() {
    assert_eq!(
        Contact::mesh_address(" Eva@KitchenBox.local ").as_deref(),
        None
    );
    assert_eq!(
        Contact::mesh_address("eva@KitchenBox.local").as_deref(),
        Some("eva@kitchenbox.local")
    );
    assert_eq!(Contact::mesh_address("eva@"), None);
    assert_eq!(Contact::mesh_address("e va@box"), None);
}
