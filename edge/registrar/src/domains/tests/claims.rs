use super::*;

#[test]
fn claims_are_bounded_and_a_live_domain_is_not_taken_twice() {
    let mut s = DomainsState::default();
    for i in 0..MAX_PER_TENANT {
        s = add(&s, "a", &format!("d{i}.example.org"), 1).unwrap();
    }
    assert!(matches!(
        add(&s, "a", "more.example.org", 1),
        Err(DomainError::Conflict(_))
    ));
    // Idempotent for the same box.
    assert_eq!(add(&s, "a", "d0.example.org", 2).unwrap(), s);
    // Waiting claims do not block another box; a live one does.
    let s = add(&s, "b", "d0.example.org", 3).unwrap();
    let mut s2 = s.clone();
    s2.claims[0].verified_at = Some(5);
    assert!(matches!(
        add(&s2, "c", "d0.example.org", 6),
        Err(DomainError::Conflict(_))
    ));
    assert!(matches!(
        remove(&s, "c", "d0.example.org"),
        Err(DomainError::NotFound)
    ));
    let s3 = remove(&s, "b", "d0.example.org").unwrap();
    assert_eq!(s3.claims.len(), MAX_PER_TENANT);
}

#[test]
fn stale_claims_and_removed_tenants_are_pruned() {
    let mut s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
    s = add(&s, "gone", "y.example.org", 0).unwrap();
    s = add(&s, "a", "z.example.org", 0).unwrap();
    s.claims[2].verified_at = Some(1);
    assert!(prune(&mut s, |t| t == "a", PENDING_TTL_SECS + 1));
    let left: Vec<&str> = s.claims.iter().map(|c| c.domain.as_str()).collect();
    assert_eq!(left, ["z.example.org"]);
}

#[test]
fn live_routes_give_each_domain_to_one_tenant() {
    let mut s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
    s = add(&s, "b", "x.example.org", 0).unwrap();
    s = add(&s, "b", "y.example.org", 0).unwrap();
    s.claims[0].verified_at = Some(20);
    s.claims[1].verified_at = Some(10);
    s.claims[2].verified_at = Some(30);
    let r = live_routes(&s);
    assert_eq!(r.get("a"), None);
    assert_eq!(
        r.get("b").unwrap(),
        &vec!["x.example.org".to_string(), "y.example.org".to_string()]
    );
}

#[test]
fn the_view_hides_the_token_until_buyers_can_pay() {
    let uuid = Machine::Uuid.text();
    let o = opts();
    let s = add(&DomainsState::default(), "a", "x.example.org", 0).unwrap();
    let v = view(&s, "a", None, None, &o);
    assert!(!v.eligible);
    assert_eq!(v.reason, Some(Problem::NoPayout));
    assert_eq!(v.target, None);
    assert_eq!(v.domains[0].txt_value, None);
    assert_eq!(v.domains[0].txt_name, "_losos-challenge.x.example.org");
    let v = view(&s, "a", None, Some(&vouched()), &o);
    assert!(v.eligible);
    assert_eq!(v.target.as_deref(), Some(o.target_for(uuid).as_str()));
    assert_eq!(
        v.domains[0].txt_value.as_deref(),
        Some(challenge_token("x.example.org", uuid, "a").as_str())
    );
    assert_eq!(v.addresses, ["203.0.113.7", "2001:db8::7"]);
    assert_eq!(view(&s, "b", None, Some(&vouched()), &o).domains.len(), 0);
}

#[test]
fn only_a_payable_seller_with_the_box_uuid_vouches() {
    use crate::market::Seller;
    let uuid = Machine::Uuid.text();
    let s = |uuid: Option<&str>| {
        Seller::build()
            .box_uuid(uuid.map(str::to_string))
            .payout(Some(
                "0x00000000000000000000000000000000000000aa".to_string(),
            ))
            .payout_solana(None)
            .done()
    };
    let v = Vouched::from_seller("t", Some(&s(Some(uuid)))).unwrap();
    assert_eq!((v.box_uuid.as_str(), v.tenant.as_str()), (uuid, "t"));
    assert!(Vouched::from_seller("t", Some(&s(None))).is_none());
    assert!(Vouched::from_seller("t", Some(&s(Some("not-a-uuid")))).is_none());
    assert!(Vouched::from_seller("t", None).is_none());
}
