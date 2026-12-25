use super::Shares;

#[test]
fn one_account_never_takes_anothers_disks() {
    let shares = Shares::default();
    let mut held: Vec<_> = (0..16).map(|_| shares.take("mesh").expect("its")).collect();
    let refused = shares.take("mesh").expect_err("more than its share");
    assert!(refused.to_string().contains("16 volumes"), "{refused}");
    held.push(shares.take("notshared").expect("the owner's own share"));
    drop(held.remove(0));
    held.push(shares.take("mesh").expect("one was given back"));
}
