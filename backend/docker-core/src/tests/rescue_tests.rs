//! What a box with a lost key does ([`Offer::rescue`]).

use crate::{LockState, Offer, Step};
use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::vec;

#[test]
fn a_box_with_a_lost_key_joins_again_only_where_a_swarm_is_offered() {
    let offered = Offer::default()
        .with_cluster(Some("c1".into()))
        .with_managers(vec!["192.168.1.2:2377".into()])
        .with_worker_token(Some("SWMTKN-w".into()))
        .with_manager_token(Some("SWMTKN-m".into()))
        .with_manager_count(2);
    let mine = Offer::default();
    let heard = vec![("beta".to_owned(), offered)];
    let step = |lock, heard: &[(String, Offer)]| Offer::rescue("alpha", &mine, lock, heard);
    assert_eq!(
        step(LockState::Lost, &heard),
        Step::Move {
            managers: vec!["192.168.1.2:2377".into()],
            token: "SWMTKN-m".into(),
            as_manager: true,
        }
    );
    assert_eq!(step(LockState::Opened, &heard), Step::Stay);
    assert_eq!(step(LockState::Stopped, &heard), Step::Stay);
    assert_eq!(step(LockState::Waiting, &heard), Step::Stay);
    // Alone, or beside a box with no Swarm: the owner decides.
    assert_eq!(step(LockState::Lost, &[]), Step::Stay);
    let idle = vec![("beta".to_owned(), Offer::default())];
    assert_eq!(step(LockState::Lost, &idle), Step::Stay);
}
