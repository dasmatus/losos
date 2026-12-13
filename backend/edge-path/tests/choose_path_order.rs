use losos_edge_path::{choose_path, Bans, Edge, EdgePath, PathRule, Source, Tier};

fn edge(name: &str, url: &str) -> Edge {
    Edge {
        name: name.into(),
        url: url.into(),
        source: Source::Lan,
        official: false,
        gateway: None,
        tunnel: Some("192.168.1.2:2333".into()),
        on_network: true,
        tier: Tier::Tertiary,
        cluster: None,
        member: None,
        official_cluster: None,
        latency_ms: None,
        version: None,
    }
}

fn held(url: &str) -> EdgePath {
    EdgePath {
        name: "held".into(),
        url: url.into(),
        source: Source::Lan,
        tunnel: "192.168.1.2:2333".into(),
        tier: Tier::Tertiary,
        cluster: None,
        member: None,
        official_cluster: None,
    }
}

fn permutations(items: &[Edge]) -> Vec<Vec<Edge>> {
    if items.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let picked = rest.remove(i);
        for mut perm in permutations(&rest) {
            perm.insert(0, picked.clone());
            out.push(perm);
        }
    }
    out
}

#[test]
fn hold_match_does_not_depend_on_input_order() {
    let mut a = edge("same", "http://a");
    a.official_cluster = None;
    a.official = false;
    let mut b = edge("same", "http://a");
    b.official_cluster = Some("o0".into());
    b.official = true;

    let hold = held("http://a");
    let rule = PathRule {
        hold: Some(&hold),
        ..PathRule::default()
    };

    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b, a], &rule);
    assert_eq!(ab, ba);
}

#[test]
fn tertiary_pick_does_not_depend_on_input_order() {
    let a = edge("a", "http://a");
    let b = edge("b", "http://b");
    let rule = PathRule::default();

    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b, a], &rule);
    assert_eq!(ab, ba);
}

#[test]
fn official_tie_does_not_depend_on_input_order() {
    let mut a = edge("a", "http://a");
    a.official = true;
    let mut b = edge("b", "http://a");
    b.official = true;
    let mut c = edge("c", "http://c");
    c.official = true;

    let rule = PathRule::default();

    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b.clone(), a.clone()], &rule);
    assert_eq!(ab, ba);

    let perms = permutations(&[a, b, c]);
    assert_eq!(perms.len(), 6);
    let mut results = perms.iter().map(|p| choose_path(p, &rule));
    let first = results.next().expect("six permutations");
    for result in results {
        assert_eq!(result, first);
    }
}

#[test]
fn current_banned_checks_every_duplicate_url_edge() {
    let a = edge("a", "http://a");
    let mut b = edge("b", "http://a");
    b.official_cluster = Some("o0".into());

    let bans = Bans {
        edges: Vec::new(),
        clusters: vec!["o0".into()],
    };
    let rule = PathRule {
        current: Some("http://a"),
        bans: Some(&bans),
        ..PathRule::default()
    };

    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b, a], &rule);

    assert_eq!(ab.left_banned, ba.left_banned);
    assert_eq!(ab.left_banned, Some("http://a".into()));
}
