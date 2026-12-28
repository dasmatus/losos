//! Official edges: spreading the boxes, and bans.

use super::support::gw;
use crate::PathEnv;
use losos_edge_path::{choose_path, Bans, Edge, EdgePath, EdgeStatus, PathRule, Source, Tier};
use std::vec::Vec;

fn official(cluster: &str, n: u8) -> Edge {
    Edge::build()
        .name(format!("edge{n}.{cluster}"))
        .url(format!("https://edge{n}.{cluster}.example"))
        .source(Source::Configured)
        .official(true)
        .gateway(None)
        .tunnel(Some(format!("edge{n}.{cluster}.example:2333")))
        .on_network(true)
        .tier(Tier::Tertiary)
        .cluster(None)
        .member(None)
        .official_cluster(Some(cluster.into()))
        .latency_ms(None)
        .version(None)
        .done()
}

fn rule<'a>(seed: &'a str, current: Option<&'a str>, bans: Option<&'a Bans>) -> PathRule<'a> {
    PathRule::default()
        .with_seed(seed)
        .with_current(current)
        .with_bans(bans)
}

#[test]
fn boxes_spread_over_the_official_edges_and_stay_on_theirs() {
    let edges = vec![
        official("eu", 1),
        official("eu", 2),
        official("us", 1),
        official("us", 2),
    ];
    let mut used = std::collections::BTreeSet::new();
    for n in 0..64 {
        let seed = format!("box{n}");
        let path = choose_path(&edges, &rule(&seed, None, None))
            .into_path()
            .unwrap();
        assert_eq!(path.tier(), Tier::Tertiary);
        used.insert(path.into_url());
    }
    assert!(used.len() >= 3, "boxes did not spread: {used:?}");
    // A box stays on the edge it uses while it answers.
    for e in &edges {
        let path = choose_path(&edges, &rule("box1", Some(e.url()), None))
            .into_path()
            .unwrap();
        assert_eq!(*path.url(), *e.url());
    }
    // An edge going away moves only its own boxes.
    let gone = edges[0].url();
    let rest: Vec<Edge> = edges.iter().filter(|e| e.url() != gone).cloned().collect();
    for n in 0..64 {
        let seed = format!("box{n}");
        let before = choose_path(&edges, &rule(&seed, None, None))
            .into_path()
            .unwrap()
            .into_url();
        let after = choose_path(&rest, &rule(&seed, Some(&before), None))
            .into_path()
            .unwrap()
            .into_url();
        if &before != gone {
            assert_eq!(after, before, "{seed} moved though its edge stayed");
        }
    }
}

#[test]
fn a_ban_moves_the_box_off_its_edge_and_off_a_whole_official_cluster() {
    let edges = vec![official("eu", 1), official("eu", 2), official("us", 1)];
    let on = "https://edge1.eu.example";
    let one = Bans::new(vec![on.into()], vec![]);
    let chosen = choose_path(&edges, &rule("box1", Some(on), Some(&one)));
    assert_ne!(*chosen.path().as_ref().unwrap().url(), on);
    assert_eq!(chosen.left_banned().as_deref(), Some(on));
    let all_eu = Bans::new(vec![], vec!["eu".into()]);
    for n in 0..32 {
        let seed = format!("box{n}");
        let chosen = choose_path(&edges, &rule(&seed, Some(on), Some(&all_eu)));
        assert_eq!(
            chosen
                .path()
                .as_ref()
                .unwrap()
                .official_cluster()
                .as_deref(),
            Some("us")
        );
    }
    // Everything banned: no path, rather than a banned one.
    let all = Bans::new(vec![], vec!["eu".into(), "us".into()]);
    assert_eq!(
        *choose_path(&edges, &rule("box1", Some(on), Some(&all))).path(),
        None
    );
    // A gateway of the box's cluster is still taken over any official edge.
    let mut with_gw = edges.clone();
    with_gw.push(gw("office", "gw-a"));
    let chosen = choose_path(&with_gw, &rule("box1", None, Some(&all_eu)));
    assert_eq!(chosen.path().as_ref().unwrap().tier(), Tier::Secondary);
}

#[test]
fn a_ban_outranks_a_custom_domain_and_the_hold_follows_the_box() {
    let edges = vec![official("eu", 1), official("us", 1)];
    let held = EdgePath::of(&edges[0]);
    // Not banned: held, even with the other edge weighing more.
    let mut status = EdgeStatus::found(edges.clone(), true, None);
    status.route(&PathRule::default().with_hold(Some(&held)).with_seed("box1"));
    assert_eq!(*status.path().as_ref().unwrap().url(), *held.url());
    assert_eq!(status.held().as_deref(), Some(held.url().as_str()));
    // Its whole official cluster banned: the box moves, and the hold
    // names the edge it moved to.
    let bans = Bans::new(vec![], vec!["eu".into()]);
    status.route(
        &PathRule::default()
            .with_hold(Some(&held))
            .with_current(Some(held.url()))
            .with_seed("box1")
            .with_bans(Some(&bans)),
    );
    assert_eq!(
        *status.path().as_ref().unwrap().url(),
        "https://edge1.us.example"
    );
    assert_eq!(status.held().as_deref(), Some("https://edge1.us.example"));
    assert_eq!(status.left_banned().as_deref(), Some(held.url().as_str()));
    assert_eq!(status.to_json()["leftBanned"], *held.url());
    // The official cluster rides the env file, so a held box knows it.
    let env = PathEnv::render(&held, None);
    assert!(
        env.contains("LOSOS_EDGE_PATH_OFFICIAL_CLUSTER=eu\n"),
        "{env}"
    );
    assert_eq!(
        PathEnv::path(&env).unwrap().official_cluster().as_deref(),
        Some("eu")
    );
}
