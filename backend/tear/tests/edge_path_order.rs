use std::fmt::Debug;

use losos_edge_path::{choose_path, Bans, Edge, EdgePath, PathRule, Source, Tier};
use tear_pbt::prelude::*;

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

fn pool(values: &[&'static str]) -> Gen<String> {
    let owned: Vec<String> = values.iter().map(|s| (*s).to_string()).collect();
    gen::constant_from(owned)
}

fn run_pair<T: Clone + Send + Sync + Debug + 'static>(exact: T, generated: Gen<T>, check: fn(&T)) {
    let input = gen::tuple((gen::constant(exact), generated));
    property(input, |_cx, (exact, case): (T, T)| {
        check(&exact);
        check(&case);
    })
    .check();
}

type HoldCase = (String, String, String, String);
fn hold_exact() -> HoldCase {
    ("same".into(), "same".into(), "http://a".into(), "o0".into())
}
fn hold_gen() -> Gen<HoldCase> {
    let generated = gen::tuple((
        pool(&["same", "a", "b"]),
        pool(&["same", "c", "d"]),
        pool(&["http://a", "http://b"]),
        pool(&["o0", "o1"]),
    ));
    gen::one_of([gen::constant(hold_exact()), generated])
}

fn check_hold(case: &HoldCase) {
    let (name_a, name_b, url, cluster) = case;
    let a = edge(name_a, url);
    let mut b = edge(name_b, url);
    b.official = true;
    b.official_cluster = Some(cluster.clone());
    let hold = EdgePath::of(&edge("held", url));
    let rule = PathRule {
        hold: Some(&hold),
        ..PathRule::default()
    };
    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    prop_assert!(choose_path(&[b, a], &rule) == ab, "hold reverse order");
}

#[tear_pbt::test]
fn hold_match_does_not_depend_on_input_order() {
    run_pair(hold_exact(), hold_gen(), check_hold);
}

type TertiaryCase = (String, String, String, String);
fn tertiary_exact() -> TertiaryCase {
    ("a".into(), "http://a".into(), "b".into(), "http://b".into())
}
fn tertiary_gen() -> Gen<TertiaryCase> {
    let generated = gen::tuple((
        pool(&["a", "c"]),
        pool(&["http://a", "http://c"]),
        pool(&["b", "d"]),
        pool(&["http://b", "http://d"]),
    ));
    gen::one_of([gen::constant(tertiary_exact()), generated])
}

fn check_tertiary(case: &TertiaryCase) {
    let (name_a, url_a, name_b, url_b) = case;
    let a = edge(name_a, url_a);
    let b = edge(name_b, url_b);
    let rule = PathRule::default();
    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    prop_assert!(choose_path(&[b, a], &rule) == ab, "tertiary reverse order");
}

#[tear_pbt::test]
fn tertiary_pick_does_not_depend_on_input_order() {
    run_pair(tertiary_exact(), tertiary_gen(), check_tertiary);
}

type OfficialCase = (String, String, String, String, String);
fn official_exact() -> OfficialCase {
    (
        "a".into(),
        "b".into(),
        "c".into(),
        "http://a".into(),
        "http://c".into(),
    )
}
fn official_gen() -> Gen<OfficialCase> {
    let generated = gen::tuple((
        pool(&["a", "x"]),
        pool(&["b", "y"]),
        pool(&["c", "z"]),
        pool(&["http://a", "http://x"]),
        pool(&["http://c", "http://y"]),
    ));
    gen::one_of([gen::constant(official_exact()), generated])
}

fn check_official(case: &OfficialCase) {
    let (name_a, name_b, name_c, shared_url, other_url) = case;
    let mut a = edge(name_a, shared_url);
    a.official = true;
    let mut b = edge(name_b, shared_url);
    b.official = true;
    let mut c = edge(name_c, other_url);
    c.official = true;
    let rule = PathRule::default();
    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b.clone(), a.clone()], &rule);
    prop_assert!(ab == ba, "official tie pair order independence");
    let edges = [a, b, c];
    let mut orders: Vec<[usize; 3]> = vec![[0, 1, 2], [0, 2, 1], [1, 0, 2]];
    orders.extend([[1, 2, 0], [2, 0, 1], [2, 1, 0]]);
    let results: Vec<_> = orders
        .into_iter()
        .map(|order| choose_path(&order.map(|i| edges[i].clone()), &rule))
        .collect();
    prop_assert_eq!(results.len(), 6, "three edges have six permutations");
    for result in results.iter().skip(1) {
        prop_assert!(result == &results[0], "official tie order independence");
    }
}

#[tear_pbt::test]
fn official_tie_does_not_depend_on_input_order() {
    run_pair(official_exact(), official_gen(), check_official);
}

type BannedCase = (String, String, String, String, bool);
fn banned_exact() -> BannedCase {
    (
        "a".into(),
        "b".into(),
        "http://a".into(),
        "o0".into(),
        false,
    )
}
fn banned_gen() -> Gen<BannedCase> {
    let generated = gen::tuple((
        pool(&["a", "x"]),
        pool(&["b", "y"]),
        pool(&["http://a", "http://b"]),
        pool(&["o0", "o1"]),
        gen::bool(),
    ));
    gen::one_of([gen::constant(banned_exact()), generated])
}

fn check_banned(case: &BannedCase) {
    let (name_a, name_b, url, cluster, first_banned) = case;
    let mut a = edge(name_a, url);
    let mut b = edge(name_b, url);
    if *first_banned {
        a.official_cluster = Some(cluster.clone());
    } else {
        b.official_cluster = Some(cluster.clone());
    }
    let bans = Bans {
        edges: Vec::new(),
        clusters: vec![cluster.clone()],
    };
    let rule = PathRule {
        current: Some(url),
        bans: Some(&bans),
        ..PathRule::default()
    };
    let ab = choose_path(&[a.clone(), b.clone()], &rule);
    let ba = choose_path(&[b, a], &rule);
    prop_assert!(ab.left_banned == ba.left_banned, "banned order");
    prop_assert!(ab.left_banned == Some(url.clone()), "banned duplicate url");
}

#[tear_pbt::test]
fn current_banned_checks_every_duplicate_url_edge() {
    run_pair(banned_exact(), banned_gen(), check_banned);
}
