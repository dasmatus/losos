use super::*;

#[test]
fn search_output_with_a_multi_line_secret() {
    let out = "[/org/freedesktop/secrets/collection/login/1]\n\
                   label = losos gpg-key Matus\n\
                   secret = -----BEGIN PGP PRIVATE KEY BLOCK-----\n\
                   \n\
                   abc = def\n\
                   -----END PGP PRIVATE KEY BLOCK-----\n\
                   created = 2026-10-14 09:00:00\n\
                   modified = 2026-10-14 09:00:00\n\
                   [/org/freedesktop/secrets/collection/login/2]\n\
                   label = losos host https://box.local\n\
                   secret = {\"url\":\"https://box.local\"}\n\
                   created = 2026-10-14 09:00:00\n";
    let items = parse_search(out);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].label, "losos gpg-key Matus");
    assert_eq!(
        items[0].secret,
        "-----BEGIN PGP PRIVATE KEY BLOCK-----\n\nabc = def\n-----END PGP PRIVATE KEY BLOCK-----"
    );
    assert_eq!(items[1].secret, "{\"url\":\"https://box.local\"}");
}

#[test]
fn memory_replaces_an_item_with_the_same_attributes() {
    let k = MemoryKeychain::new();
    k.store(&[("service", "losos"), ("kind", "host")], "a", "1")
        .unwrap();
    k.store(&[("service", "losos"), ("kind", "host")], "b", "2")
        .unwrap();
    assert_eq!(k.len(), 1);
    assert_eq!(k.lookup(&[("kind", "host")]).unwrap().as_deref(), Some("2"));
    k.clear(&[("service", "losos")]).unwrap();
    assert!(k.is_empty());
}
