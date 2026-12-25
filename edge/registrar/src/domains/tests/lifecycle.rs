use super::*;

#[test]
fn a_domain_goes_live_only_with_both_records_and_a_ready_account() {
    let uuid = Machine::Uuid.text();
    let o = opts();
    let c = claim("cloud.example.org", "mattbox");
    let v = vouched();

    let live = evaluate(
        &c,
        Some(&v),
        None,
        &o,
        false,
        &good(&o, "cloud.example.org"),
        200,
    );
    assert_eq!(live.verified_at, Some(200));
    assert_eq!(live.problem, None);
    assert!(live.txt_found && live.points_here);

    let no_cname = Observed {
        addrs: Ok(vec![(1, "198.51.100.1".to_string())]),
        ..good(&o, "cloud.example.org")
    };
    let w = evaluate(&c, Some(&v), None, &o, false, &no_cname, 200);
    assert_eq!(w.verified_at, None);
    assert_eq!(w.problem, Some(Problem::NotPointing));
    assert!(w.txt_found);

    let no_txt = Observed {
        txt: Ok(vec!["v=spf1 -all".to_string()]),
        ..good(&o, "cloud.example.org")
    };
    let w = evaluate(&c, Some(&v), None, &o, false, &no_txt, 200);
    assert_eq!(w.problem, Some(Problem::TxtMissing));

    // Another box's token, or this box's for another domain, is wrong.
    let other = Observed {
        txt: Ok(vec![challenge_token(
            "cloud.example.org",
            uuid,
            "tenant-other",
        )]),
        ..good(&o, "cloud.example.org")
    };
    let w = evaluate(&c, Some(&v), None, &o, false, &other, 200);
    assert_eq!(w.problem, Some(Problem::TxtWrong));
    assert_eq!(w.verified_at, None);

    let w = evaluate(
        &c,
        None,
        None,
        &o,
        false,
        &good(&o, "cloud.example.org"),
        200,
    );
    assert_eq!(w.problem, Some(Problem::NoPayout));
    assert_eq!(w.verified_at, None);

    let w = evaluate(
        &c,
        Some(&v),
        None,
        &o,
        true,
        &good(&o, "cloud.example.org"),
        200,
    );
    assert_eq!(w.problem, Some(Problem::TakenElsewhere));
}

#[test]
fn an_apex_with_the_edge_address_counts_as_pointing() {
    let o = opts();
    assert!(points_here(&[(1, "203.0.113.7".into())], "x", &o));
    assert!(points_here(&[(28, "2001:db8::7".into())], "x", &o));
    assert!(!points_here(&[(1, "203.0.113.8".into())], "x", &o));
    assert!(points_here(&[(5, "X.".into())], "x", &o));
    assert!(!points_here(&[(16, "203.0.113.7".into())], "x", &o));
}

#[test]
fn a_live_domain_survives_two_bad_lookups_and_lapses_on_the_third() {
    let o = opts();
    let v = vouched();
    let c = evaluate(
        &claim("cloud.example.org", "mattbox"),
        Some(&v),
        None,
        &o,
        false,
        &good(&o, "cloud.example.org"),
        200,
    );
    let gone = Observed {
        txt: Ok(vec![]),
        addrs: Err("timeout".into()),
        wallet: None,
    };
    let c1 = evaluate(&c, Some(&v), None, &o, false, &gone, 300);
    assert!(c1.live() && c1.failures == 1);
    assert_eq!(c1.problem, Some(Problem::LookupFailed));
    let c2 = evaluate(&c1, Some(&v), None, &o, false, &gone, 400);
    assert!(c2.live() && c2.failures == 2);
    // A good answer in between resets the count.
    let back = evaluate(
        &c2,
        Some(&v),
        None,
        &o,
        false,
        &good(&o, "cloud.example.org"),
        450,
    );
    assert!(back.live() && back.failures == 0);
    let c3 = evaluate(
        &evaluate(&c2, Some(&v), None, &o, false, &gone, 500),
        Some(&v),
        None,
        &o,
        false,
        &gone,
        600,
    );
    assert!(!c3.live());
    // No longer payable: offline at once, no grace.
    let s = evaluate(
        &c,
        None,
        None,
        &o,
        false,
        &good(&o, "cloud.example.org"),
        300,
    );
    assert!(!s.live());
}
