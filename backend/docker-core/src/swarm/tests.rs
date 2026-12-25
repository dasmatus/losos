use super::SwarmJoin;

#[test]
fn a_join_needs_a_host_port_manager_and_a_token() {
    let joined = SwarmJoin::check(" 192.168.1.2:2377 ", " tok ").unwrap();
    assert_eq!(joined, ("192.168.1.2:2377".into(), "tok".into()));
    for bad in ["", "192.168.1.2", "host:port", ":2377"] {
        assert!(SwarmJoin::check(bad, "tok").is_err(), "{bad}");
    }
    assert!(SwarmJoin::check("192.168.1.2:2377", "  ").is_err());
}
