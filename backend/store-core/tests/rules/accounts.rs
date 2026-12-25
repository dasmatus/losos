//! The accounts a service may run as.

use losos_apps_core::RunAs;
use losos_store_core::{Accounts, Declined, Sides, StoreKind, Unavailable};

fn accounts(storage: bool, cluster: bool, locally: bool) -> Accounts {
    Accounts::of(
        Sides::build()
            .storage(storage)
            .cluster(cluster)
            .locally(locally)
            .done(),
    )
}

#[test]
fn an_account_opens_with_its_side() {
    assert_eq!(accounts(true, false, false).open(), [RunAs::Notshared]);
    assert_eq!(
        accounts(true, true, true).open(),
        [RunAs::Notshared, RunAs::Shared, RunAs::Kindashared]
    );
}

#[test]
fn only_a_service_gets_an_account() {
    let closed = accounts(false, false, false);
    assert_eq!(closed.decide(StoreKind::Skill, None), Ok(None));
    assert_eq!(
        closed.decide(StoreKind::Service, None),
        Ok(Some(RunAs::Notshared))
    );
    assert!(matches!(
        closed.decide(StoreKind::Skill, Some(RunAs::Shared)),
        Err(Declined::Asked(_))
    ));
    assert_eq!(
        closed.decide(StoreKind::Service, Some(RunAs::Shared)),
        Err(Declined::Closed(Unavailable::SharedSideOff))
    );
}
