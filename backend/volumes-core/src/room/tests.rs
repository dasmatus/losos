use alloc::string::ToString as _;
use alloc::vec;

use super::Room;
use crate::state::About;

fn about(name: &str, peers: &[&str], free: u64) -> About {
    About::build()
        .name(name.into())
        .peers(peers.iter().map(|peer| (*peer).to_string()).collect())
        .shares(true)
        .free(free)
        .used(0)
        .pool(vec![])
        .apart(true)
        .done()
}

#[test]
fn boxes_not_paired_with_each_other_do_not_add_up() {
    let alpha = about("alpha", &["beta", "gamma"], 50);
    let beta = about("beta", &["alpha"], 90);
    let gamma = about("gamma", &["alpha"], 70);
    assert_eq!(
        Room::together(&alpha, [&gamma, &beta].into_iter()).0,
        [50, 90]
    );

    let beta = about("beta", &["alpha", "gamma"], 90);
    let gamma = about("gamma", &["alpha", "beta"], 70);
    let all = Room::together(&alpha, [&gamma, &beta].into_iter());
    assert_eq!(all.0, [50, 90, 70]);

    let keeps = gamma.with_shares(false);
    assert_eq!(
        Room::together(&alpha, [&beta, &keeps].into_iter()).0,
        [50, 90]
    );
    // A volume made on a box that does not share still has a copy there.
    let gamma = Room::together(&keeps, [&alpha, &beta].into_iter());
    assert_eq!(gamma.0, [70, 90, 50]);
}

#[test]
fn copies_never_share_a_box() {
    assert_eq!(Room(vec![100, 100, 100]).for_copies(3), 100);
    assert_eq!(Room(vec![900, 100, 50]).for_copies(3), 50, "the smallest");
    assert_eq!(Room(vec![900, 100, 50]).for_copies(2), 150);
    assert_eq!(Room(vec![100; 4]).for_copies(2), 200);
    assert_eq!(Room(vec![70, 30]).for_copies(1), 100);
}

#[test]
fn too_few_boxes_have_no_room() {
    assert_eq!(Room(vec![100, 100]).for_copies(3), 0);
    assert_eq!(Room(vec![]).for_copies(0), 0);
}

#[test]
fn a_box_with_an_older_losos_takes_no_sealed_volume() {
    let one = about("a", &["b"], 1);
    let old: About = serde_json::from_str(r#"{"name":"b","peers":["a"],"shares":true,"free":1}"#)
        .expect("an older box's words");
    assert!(one.paired_with(&old));
    assert!(!one.knows(&old) && !old.knows(&one));
    assert!(one.knows(&about("b", &["a"], 1)));
}
