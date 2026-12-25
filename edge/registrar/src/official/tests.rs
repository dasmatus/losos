use super::*;

fn peer(cluster: &str, n: u8) -> OfficialPeer {
    OfficialPeer {
        cluster: cluster.into(),
        url: format!("https://edge{n}.{cluster}.example"),
        tunnel: format!("edge{n}.{cluster}.example:2333"),
    }
}

#[test]
fn a_peer_parses_and_a_bad_one_does_not() {
    let p = OfficialPeer::parse("eu,https://edge1.example/,edge1.example:2333").unwrap();
    assert_eq!(p.url, "https://edge1.example");
    assert!(OfficialPeer::parse("eu,https://edge1.example").is_err());
    assert!(OfficialPeer::parse("EU!,https://edge1.example,edge1.example:2333").is_err());
    assert!(OfficialPeer::parse("eu,ftp://x,edge1.example:2333").is_err());
    assert!(OfficialPeer::parse("eu,https://x,edge1.example:0").is_err());
}

#[test]
fn boxes_spread_stay_and_leave_only_a_banned_edge() {
    let peers = vec![peer("eu", 1), peer("eu", 2), peer("us", 1), peer("us", 2)];
    let none = Bans::default();
    // Many boxes land on more than one edge.
    let mut used = std::collections::BTreeSet::new();
    for n in 0..64 {
        used.insert(
            pick(&peers, &format!("box{n}"), None, &none)
                .unwrap()
                .url
                .clone(),
        );
    }
    assert!(used.len() >= 3, "{used:?}");
    // A box stays on its edge while it is fine, whatever the weights say.
    for p in &peers {
        assert_eq!(pick(&peers, "box1", Some(&p.url), &none).unwrap(), p);
    }
    // Its edge banned: it moves, and only it.
    let first = pick(&peers, "box1", None, &none).unwrap().clone();
    let bans = Bans {
        edges: vec![first.url.clone()],
        clusters: vec![],
    };
    let moved = pick(&peers, "box1", Some(&first.url), &bans).unwrap();
    assert_ne!(moved.url, first.url);
    // The whole cluster banned: off every edge behind that balancer.
    let bans = Bans {
        edges: vec![],
        clusters: vec!["eu".into()],
    };
    for n in 0..32 {
        let p = pick(
            &peers,
            &format!("box{n}"),
            Some("https://edge1.eu.example"),
            &bans,
        )
        .unwrap();
        assert_eq!(p.cluster, "us");
    }
    let all = Bans {
        edges: vec![],
        clusters: vec!["eu".into(), "us".into()],
    };
    assert_eq!(pick(&peers, "box1", None, &all), None);
    assert!(all.banned("https://edge9.us.example/", Some("us")));
    assert!(!all.banned("https://edge9.us.example/", None));
}
