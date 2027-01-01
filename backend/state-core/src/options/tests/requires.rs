use super::*;

/// A box that runs the Store on Docker and fetches from one signed cache.
fn box_doc() -> OptionsDoc {
    OptionsDoc::parse(include_str!("requires.json")).unwrap()
}

fn refusal(lines: &str) -> Option<String> {
    let body = alloc::format!("{{ ... }}:\n{{\n{lines}\n}}\n");
    box_doc().check_body(&body).err().map(Rejected::into_value)
}

#[test]
fn docker_off_under_the_store_is_refused_until_the_store_is_off_too() {
    assert_eq!(
        refusal("  losos.docker.enable = false;").unwrap(),
        "losos.store.enable needs losos.docker.enable, which is off: turn that on, or turn this off"
    );
    assert_eq!(
        refusal("  losos.docker.enable = false;\n  losos.store.enable = false;"),
        None
    );
}

#[test]
fn a_switch_turned_on_over_one_that_is_off_is_refused() {
    let on = "  losos.cluster.enable = true;";
    assert!(refusal(&alloc::format!(
        "{on}\n  losos.store.enable = false;\n  losos.docker.enable = false;"
    ))
    .unwrap()
    .starts_with("losos.cluster.enable needs losos.docker.enable"));
    // Without a line for Docker the mesh module turns it on by itself.
    assert_eq!(refusal(on), None);
}

#[test]
fn a_cache_without_a_key_is_refused_and_the_shipped_one_is_not() {
    assert_eq!(refusal(""), None);
    assert_eq!(
        refusal("  losos.cache.trustedPublicKeys = [ ];").unwrap(),
        "losos.cache.substituters needs losos.cache.trustedPublicKeys, which is empty: fill that in, or empty this"
    );
    assert_eq!(
        refusal("  losos.cache.trustedPublicKeys = [ ];\n  losos.cache.substituters = [ ];"),
        None
    );
}

#[test]
fn a_value_is_refused_while_the_one_it_needs_is_empty() {
    let join = "  losos.identity.rqlite.join = [ \"a:4002\" ];";
    assert!(refusal(join).unwrap().contains("which is empty"));
    let address = "  losos.identity.rqlite.advertiseAddr = \"10.0.0.2\";";
    assert_eq!(refusal(&alloc::format!("{join}\n{address}")), None);
    let blank = "  losos.identity.rqlite.advertiseAddr = null;";
    assert!(refusal(&alloc::format!("{join}\n{blank}")).is_some());
}
