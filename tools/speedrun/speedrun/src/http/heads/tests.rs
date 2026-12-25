use super::Heads;

#[test]
fn a_server_may_not_name_a_workspace_outside_the_clone() {
    let id = "0".repeat(64);
    assert!(Heads::parse(&format!("main {id}\nfeature-1 {id}\n")).is_ok());
    for name in ["../../.ssh", "a/b", "..", "."] {
        assert!(Heads::parse(&format!("{name} {id}\n")).is_err(), "{name}");
    }
}
