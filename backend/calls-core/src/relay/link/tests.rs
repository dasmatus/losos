use super::*;

#[test]
fn a_quiet_link_outlives_two_lost_keep_alives() {
    assert!(Relay::keep_alive() * 3 < Relay::idle_lasts());
}

#[test]
fn the_name_is_one_a_client_may_ask_for() {
    let name = Relay::server_name();
    assert!(name
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte == b'-'));
}
