use super::*;

fn edge_with_one_of_everything(f: &mut FakeLosos) {
    f.market_routes_mut().insert(
        "POST /domains/list".into(),
        (
            200,
            r#"{"eligible":true,"domains":[{"domain":"cloud.example.org"},{"domain":"git.example.org"}],"wallet":{"address":"0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed"}}"#.into(),
        ),
    );
    f.market_routes_mut()
        .insert("POST /domains/remove".into(), (200, "{}".into()));
    f.market_routes_mut()
        .insert("POST /domains/wallet".into(), (200, "{}".into()));
    f.market_routes_mut().insert(
        "POST /market/account".into(),
        (
            200,
            r#"{"listings":[{"id":"lst_aa","active":true},{"id":"lst_bb","active":false}]}"#.into(),
        ),
    );
    f.market_routes_mut()
        .insert("POST /market/listings/close".into(), (204, String::new()));
    f.market_routes_mut()
        .insert("POST /deregister".into(), (204, String::new()));
}

#[test]
fn after_the_countdown_the_box_leaves_its_edge_resets_and_restarts() {
    let mut f = with_bucket();
    edge_with_one_of_everything(&mut f);
    f.set_config(vec!["losos.hostName = \"kitchen\";".into()]);
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::Resetting));
    let e = f.state().erase().clone().unwrap();
    assert!(e.outside().had_edge() && e.outside().left_edge());
    assert_eq!(e.outside().domains_removed(), 2);
    assert_eq!(e.outside().listings_closed(), 1, "only the open listing");
    assert_eq!(*e.outside().problems(), [] as [std::string::String; 0]);
    // The box's names stop paying its wallet before it leaves.
    let unbind = Op::DomainWallet {
        address: None,
        signature: None,
    };
    let at = |op: &Op| f.market_ops().iter().position(|o| o == op).unwrap();
    assert!(at(&unbind) < at(&Op::Deregister));
    // Deregistering comes last, after everything else that names this
    // box on the edge.
    assert_eq!(f.market_ops().last(), Some(&Op::Deregister));
    // The defaults were written, under a freshly drawn name, and are
    // being built.
    let written = f.config().join("\n");
    let name = crate::host_name::HostName::read_from(&written);
    assert!(name.is_picked(), "{name:?}");
    assert_eq!(
        crate::host_name::HostName::shared_view(&written).trim(),
        crate::overrides::Overrides::shipped().trim()
    );
    assert!(f.spawned());
    assert!(!f.rebooted(), "not before the rebuild has finished");
    tick(&mut f).unwrap();
    assert!(!f.rebooted());
    f.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Done);
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::Restarting));
    assert!(f.rebooted());
    assert_eq!(f.erase_report().as_ref().unwrap().domains_removed(), 2);
    // And it cannot be stopped any more.
    assert!(cmd_erase_cancel(&mut f)
        .unwrap_err()
        .downcast_ref::<Busy>()
        .is_some());
}

#[test]
fn a_wallet_the_edge_will_not_unbind_is_noted() {
    let mut f = with_bucket();
    edge_with_one_of_everything(&mut f);
    f.market_routes_mut()
        .insert("POST /domains/wallet".into(), (502, String::new()));
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    let e = f.state().erase().clone().unwrap();
    assert_eq!(e.phase(), Phase::Resetting);
    assert_eq!(*e.outside().problems(), vec!["wallet"]);
    assert!(e.outside().left_edge());
}

#[test]
fn no_wallet_bound_means_no_unbind() {
    let mut f = with_bucket();
    edge_with_one_of_everything(&mut f);
    f.market_routes_mut().insert(
        "POST /domains/list".into(),
        (
            200,
            r#"{"eligible":true,"domains":[],"wallet":null}"#.into(),
        ),
    );
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    assert!(!f
        .market_ops()
        .iter()
        .any(|o| matches!(o, Op::DomainWallet { .. })));
    assert_eq!(
        f.state()
            .erase()
            .clone()
            .unwrap()
            .outside()
            .problems()
            .len(),
        0
    );
}

#[test]
fn an_edge_that_does_not_answer_is_noted_not_fatal() {
    let mut f = FakeLosos::new();
    f.market_routes_mut()
        .insert("POST /domains/list".into(), (500, String::new()));
    f.market_routes_mut()
        .insert("POST /deregister".into(), (502, String::new()));
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    let e = f.state().erase().clone().unwrap();
    assert_eq!(e.phase(), Phase::Resetting);
    assert_eq!(*e.outside().problems(), vec!["domains", "registry"]);
    assert!(!e.outside().left_edge());
}

#[test]
fn a_box_with_no_edge_skips_leaving() {
    let mut f = FakeLosos::new();
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    let e = f.state().erase().clone().unwrap();
    assert!(!e.outside().had_edge());
    assert_eq!(*e.outside().problems(), [] as [std::string::String; 0]);
}

#[test]
fn a_failed_settings_rebuild_does_not_hold_the_erase_back() {
    let mut f = FakeLosos::new();
    cmd_erase(&mut f, false).unwrap();
    *f.clock_mut() += 900;
    tick(&mut f).unwrap();
    f.state_mut()
        .rebuild_mut()
        .as_mut()
        .unwrap()
        .set_state(RebuildState::Failed);
    tick(&mut f).unwrap();
    assert!(f.rebooted());
}

#[test]
fn nothing_starts_while_an_erase_runs() {
    let mut f = with_bucket();
    cmd_erase(&mut f, false).unwrap();
    for err in [
        cmd_erase(&mut f, false).unwrap_err(),
        cmd_backup_run(&mut f).unwrap_err(),
        cmd_restore(&mut f, recovery_code()).unwrap_err(),
    ] {
        assert!(err.downcast_ref::<Busy>().is_some());
    }
}

#[test]
fn the_view_shows_the_countdown_and_hides_the_secret() {
    let mut f = with_bucket();
    f.set_clock(50);
    cmd_erase(&mut f, false).unwrap();
    f.set_clock(150);
    let v = cmd_backup(&mut f).unwrap();
    assert_eq!(v["erase"]["phase"], "waiting");
    assert_eq!(v["erase"]["secondsLeft"], 800);
    assert_eq!(v["erase"]["cancellable"], true);
    assert_eq!(v["graceSeconds"], 900);
    assert!(!v.to_string().contains("secretEXAMPLE"));
}
