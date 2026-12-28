use super::*;

#[test]
fn a_port_is_not_part_of_the_name() {
    for (host, name) in [
        ("losos.local", "losos.local"),
        ("losos.local:8080", "losos.local"),
        ("[fd00::1]", "[fd00::1]"),
        ("[fd00::1]:80", "[fd00::1]"),
    ] {
        assert_eq!(Named::without_port(host), name);
    }
}
