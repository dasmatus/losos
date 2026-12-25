//! What a box does with the offers it hears ([`Offer::plan`]).

use crate::{Offer, Step, Swarm, SwarmJoin, SwarmNode};
use alloc::string::{String, ToString as _};
use alloc::vec;

fn manager(count: usize) -> Offer {
    Offer::default()
        .with_cluster(Some("c1".into()))
        .with_managers(vec!["10.0.0.1:2377".into()])
        .with_worker_token(Some("SWMTKN-w".into()))
        .with_manager_token(Some("SWMTKN-m".into()))
        .with_manager_count(count)
        .with_nodes(count)
        .with_services(0)
}

#[test]
fn the_lowest_named_box_starts_the_swarm() {
    let heard = vec![("b".to_string(), Offer::default())];
    assert_eq!(
        Offer::plan("a", &Offer::default(), &Swarm::Alone, &heard),
        Step::Init
    );
    assert_eq!(
        Offer::plan("c", &Offer::default(), &Swarm::Alone, &heard),
        Step::Wait {
            starter: "b".into()
        }
    );
    assert_eq!(
        Offer::plan("solo", &Offer::default(), &Swarm::Alone, &[]),
        Step::Init
    );
}

#[test]
fn a_box_joins_as_a_manager_until_there_are_three() {
    let heard = vec![("z".to_string(), manager(1))];
    assert_eq!(
        Offer::plan("a", &Offer::default(), &Swarm::Alone, &heard),
        Step::Join {
            managers: vec!["10.0.0.1:2377".into()],
            token: "SWMTKN-m".into(),
            as_manager: true
        }
    );
    let heard = vec![("z".to_string(), manager(3))];
    let Step::Join {
        token, as_manager, ..
    } = Offer::plan("a", &Offer::default(), &Swarm::Alone, &heard)
    else {
        panic!("a box in no Swarm joins the one offered")
    };
    assert_eq!((token.as_str(), as_manager), ("SWMTKN-w", false));
}

#[test]
fn a_box_in_a_swarm_stays_and_its_own_offer_is_ignored() {
    let join = SwarmJoin::build()
        .managers(vec![])
        .worker_token(String::new())
        .manager_token(String::new())
        .done();
    let swarm = Swarm::Manager {
        cluster: "c1".into(),
        join,
    };
    assert_eq!(Offer::plan("a", &Offer::default(), &swarm, &[]), Step::Stay);
    let heard = vec![("a".to_string(), manager(1))];
    assert_eq!(
        Offer::plan("a", &Offer::default(), &Swarm::Alone, &heard),
        Step::Init
    );
}

#[test]
fn an_offer_reads_back_only_from_its_own_text() {
    let offer = manager(2);
    let text = offer.text().unwrap();
    assert!(text.starts_with(Offer::header()));
    assert_eq!(Offer::parse(&text), Some(offer));
    assert_eq!(Offer::parse("services.foo = true;"), None);
}

fn lone(cluster: &str) -> Offer {
    manager(1).with_cluster(Some(cluster.into()))
}

fn manager_at(cluster: &str) -> Swarm {
    Swarm::Manager {
        cluster: cluster.into(),
        join: SwarmJoin::build()
            .managers(vec![])
            .worker_token(String::new())
            .manager_token(String::new())
            .done(),
    }
}

#[test]
fn boxes_that_each_started_a_swarm_end_in_one() {
    let mine = lone("cb");
    let heard = vec![("a".to_string(), lone("ca")), ("c".to_string(), lone("cc"))];
    let Step::Move { as_manager, .. } = Offer::plan("b", &mine, &manager_at("cb"), &heard) else {
        panic!("a lone empty Swarm moves to the lower-named box's")
    };
    assert!(as_manager);
    let mine = lone("ca");
    let heard = vec![("b".to_string(), lone("cb"))];
    assert_eq!(
        Offer::plan("a", &mine, &manager_at("ca"), &heard),
        Step::Stay
    );
    let bigger = manager(2).with_cluster(Some("cz".into())).with_nodes(2);
    let heard = vec![("z".to_string(), bigger)];
    assert!(matches!(
        Offer::plan("a", &lone("ca"), &manager_at("ca"), &heard),
        Step::Move { .. }
    ));
}

#[test]
fn a_swarm_with_work_or_a_second_box_never_moves() {
    let heard = vec![("a".to_string(), lone("ca"))];
    let busy = lone("cb").with_services(1);
    assert_eq!(
        Offer::plan("b", &busy, &manager_at("cb"), &heard),
        Step::Stay
    );
    let two = lone("cb").with_nodes(2);
    assert_eq!(
        Offer::plan("b", &two, &manager_at("cb"), &heard),
        Step::Stay
    );
}

fn node(id: &str, hostname: &str, status: &str) -> SwarmNode {
    SwarmNode::build()
        .id(id.into())
        .hostname(hostname.into())
        .role("manager".into())
        .status(losos_states::State::read(status))
        .availability("active".into())
        .addr(String::new())
        .done()
}

#[test]
fn only_a_dead_entry_beside_a_living_one_is_a_ghost() {
    let nodes = vec![
        node("1", "gamma", "down"),
        node("2", "gamma", "ready"),
        node("3", "beta", "down"),
    ];
    let ghosts = SwarmNode::ghosts(&nodes);
    assert_eq!(ghosts.len(), 1);
    assert_eq!(*ghosts[0].id(), "1");
}

#[test]
fn services_nobody_could_count_are_offered_as_work() {
    let offer = Offer::of(&manager_at("c1"), &[], None);
    assert_eq!((offer.manager_count(), offer.nodes()), (1, 1));
    assert_eq!(offer.services(), usize::MAX);
    assert_eq!(Offer::of(&Swarm::Alone, &[], None), Offer::default());
}
