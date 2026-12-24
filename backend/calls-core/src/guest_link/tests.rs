//! Only this call's link comes out of the edge's answer.

use super::*;

impl GuestLink<'static> {
    fn sample() -> Self {
        GuestLink {
            call: "0123456789abcdef0123456789abcdef",
            invite: "fedcba9876543210fedcba9876543210",
        }
    }
}

#[test]
fn only_a_link_to_this_call_on_a_plain_host_passes() {
    let link = GuestLink::sample();
    let (call, invite) = (link.call, link.invite);
    let good = format!("https://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}");
    link.check(&good).unwrap();
    for bad in [
        format!("http://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}"),
        format!("https://evil.example@mattbox/calls/guest/?call={call}&invite={invite}"),
        format!("https://mattbox.losos.cfd/calls/guest/?call={invite}&invite={call}"),
        format!("https://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}#x"),
        format!("https://mattbox.losos.cfd/other/?call={call}&invite={invite}"),
        "javascript:alert(1)".to_string(),
    ] {
        assert!(link.check(&bad).is_err(), "{bad}");
    }
}

#[test]
fn the_edges_answer_is_a_link_or_a_reason() {
    let link = GuestLink::sample();
    let (call, invite) = (link.call, link.invite);
    let url = format!("https://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}");
    let said = format!("{{\"url\":\"{url}\"}}\n200");
    assert_eq!(link.read(&said, ""), Ok(url));
    let why = |said: &str, errors: &str| link.read(said, errors).unwrap_err();
    assert_eq!(
        why("{\"error\":\"no\"}\n403", ""),
        "the edge answered 403 {\"error\":\"no\"}"
    );
    assert_eq!(
        why("\n000", "curl: (7) no route\n"),
        "the edge answered 000 curl: (7) no route"
    );
    assert_eq!(why("{}\n200", ""), "the edge's answer has no url");
    assert_eq!(
        why("{\"url\":\"https://a/b\"}\n200", ""),
        "an unexpected link: https://a/b"
    );
}
