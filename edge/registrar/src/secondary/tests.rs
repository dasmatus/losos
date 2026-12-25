use super::*;

fn secret() -> &'static str {
    "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff"
}

fn file(member: &str, peers: &[&str]) -> ClusterFile {
    ClusterFile {
        name: "office".into(),
        member: member.into(),
        secret: secret().into(),
        peers: peers.iter().map(|p| (*p).to_string()).collect(),
    }
}

fn msg(member: &str, url: &str, boxes: Vec<SyncBox>, at: u64) -> SyncMsg {
    SyncMsg {
        cluster: "office".into(),
        member: member.into(),
        url: url.into(),
        tunnel: format!("{member}.local:2333"),
        at,
        boxes,
        peers: vec![],
    }
}

fn seen(id: &str, ago: u64) -> SyncBox {
    SyncBox {
        id: id.into(),
        hostname: format!("{id}.acme.losos.cfd"),
        token: "t".repeat(40),
        seen_ago_secs: Some(ago),
    }
}

#[test]
fn the_file_must_name_a_cluster_a_member_and_a_real_secret() {
    assert_eq!(file("gw-a", &["http://gw-b.local:8443"]).fault(), None);
    let mut f = file("gw-a", &[]);
    f.secret = "short".into();
    assert!(f.fault().unwrap().contains("secret"));
    let mut f = file("gw-a", &[]);
    f.name = "Office Two".into();
    assert!(f.fault().unwrap().contains("cluster name"));
    assert!(file("gw-a", &["javascript:alert(1)"])
        .fault()
        .unwrap()
        .contains("peer"));
}

#[test]
fn a_message_is_taken_only_with_the_secret_and_a_close_clock() {
    let body = br#"{"cluster":"office"}"#;
    let m = mac(secret(), body);
    assert!(verify_mac(secret(), body, &m));
    assert!(!verify_mac(secret(), br#"{"cluster":"other"}"#, &m));
    assert!(!verify_mac(&"f".repeat(64), body, &m));
    assert!(!verify_mac(secret(), body, "not hex"));

    let own = file("gw-a", &[]);
    let now = 1_000_000;
    assert_eq!(
        msg("gw-b", "http://gw-b.local:8443", vec![], now).fault(&own, now),
        None
    );
    assert!(msg("gw-b", "http://gw-b.local:8443", vec![], now - 301)
        .fault(&own, now)
        .unwrap()
        .contains("clock"));
    assert!(msg("gw-a", "http://gw-a.local:8443", vec![], now)
        .fault(&own, now)
        .unwrap()
        .contains("own name"));
    let mut other = msg("gw-b", "http://gw-b.local:8443", vec![], now);
    other.cluster = "lab".into();
    assert!(other.fault(&own, now).unwrap().contains("another cluster"));
}

#[test]
fn the_gateway_that_heard_a_box_last_relays_it() {
    let peers = Peers::default();
    let now = Instant::now();
    // gw-b heard box1 2 s ago and box2 60 s ago.
    peers.record(
        &msg(
            "gw-b",
            "http://gw-b.local:8443",
            vec![seen("box1", 2), seen("box2", 60)],
            0,
        ),
        "http://gw-a.local:8443",
        now,
    );
    let ten_ago = now.checked_sub(Duration::from_secs(10)).unwrap();
    // gw-a heard both 10 s ago: box2 is gw-a's, box1 is gw-b's.
    assert!(!peers.holds("gw-a", "box1", ten_ago));
    assert!(peers.holds("gw-a", "box2", ten_ago));
    // A box no peer has heard is held by whoever has it.
    assert!(peers.holds("gw-a", "box3", ten_ago));
    // A tie goes to the lower name, from either side.
    assert!(holder_is_mine((now, "gw-a"), (now, "gw-b")));
    assert!(!holder_is_mine((now, "gw-b"), (now, "gw-a")));
}

#[test]
fn peers_are_learned_from_messages_and_never_include_this_gateway() {
    let peers = Peers::default();
    let own = file("gw-b", &["http://gw-a.local:8443"]);
    let self_url = "http://gw-b.local:8443";
    assert_eq!(peers.urls(&own, self_url), ["http://gw-a.local:8443"]);
    let mut m = msg("gw-a", "http://gw-a.local:8443", vec![], 0);
    m.peers = vec![
        "http://gw-c.local:8443".into(),
        self_url.into(),
        "file:///etc/passwd".into(),
    ];
    peers.record(&m, self_url, Instant::now());
    assert_eq!(
        peers.urls(&own, self_url),
        ["http://gw-a.local:8443", "http://gw-c.local:8443"]
    );
    assert_eq!(peers.members(), ["gw-a"]);
    let alive = peers.alive(Duration::from_secs(30), Instant::now());
    assert_eq!(alive.len(), 1);
    assert_eq!(alive[0].tunnel, "gw-a.local:2333");
    // Another cluster's file starts the table over.
    let mut moved = own.clone();
    moved.name = "lab".into();
    assert_eq!(peers.urls(&moved, self_url), ["http://gw-a.local:8443"]);
    assert_eq!(peers.members(), [] as [std::string::String; 0]);
}

#[test]
fn only_a_box_with_a_name_and_a_token_is_enrolled_from_a_peer() {
    assert!(enrollable(&seen("box1", 1)));
    let mut b = seen("box1", 1);
    b.token = String::new();
    assert!(!enrollable(&b));
    let mut b = seen("Box.One", 1);
    b.token = "x".repeat(40);
    assert!(!enrollable(&b));
}

#[test]
fn the_tier_follows_from_the_two_ends() {
    assert_eq!(Role::Gateway.box_tier(), Tier::Secondary);
    assert_eq!(Role::Hub.box_tier(), Tier::Tertiary);
    assert_eq!(
        serde_json::to_string(&Tier::Primary).unwrap(),
        "\"primary\""
    );
    let info: Info = serde_json::from_str(r#"{"role":"gateway","tier":"secondary","cluster":null,"member":null,"gateways":[],"main":false}"#).unwrap();
    assert_eq!(info.role, Role::Gateway);
}
