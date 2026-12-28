use super::*;

#[test]
fn the_wallet_record_at_an_owners_domain_is_read_as_ens_reads_it() {
    let a = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
    let txt = |name: &str, text: &str| (name.to_string(), 16, format!("\"{text}\""));
    let record = ens_record(a);
    let d = "example.org";
    assert_eq!(
        wallet_seen(d, &[txt("example.org.", &record)], true, a),
        WalletSeen::Found
    );
    assert_eq!(
        wallet_seen(d, &[txt("Example.org", &record.to_uppercase())], true, a),
        WalletSeen::Found
    );
    assert_eq!(
        wallet_seen(d, &[txt("example.org", &record)], false, a),
        WalletSeen::Unsigned
    );
    assert_eq!(
        wallet_seen(d, &[txt("example.org", "v=spf1 -all")], true, a),
        WalletSeen::Missing
    );
    assert_eq!(wallet_seen(d, &[], true, a), WalletSeen::Missing);
    assert_eq!(
        wallet_seen(
            d,
            &[txt(
                "example.org",
                &ens_record("0x1111111111111111111111111111111111111111")
            )],
            true,
            a
        ),
        WalletSeen::Other
    );
    // The right address is not enough: another resolver, or one whose
    // answer wallets cannot decode, does not pay this wallet.
    for wrong in [
        record.replace(ENS_RESOLVER, "nonexistent.invalid"),
        format!("ENS1 2.dnsname.ens.eth a[60]={a}"),
        format!("{record} extra"),
    ] {
        assert_eq!(
            wallet_seen(d, &[txt("example.org", &wrong)], true, a),
            WalletSeen::Other,
            "{wrong}"
        );
        // Nor does it pay beside the right record, in either order.
        let both = [record.as_str(), &wrong, &record].map(|text| txt(d, text));
        assert_eq!(wallet_seen(d, &both[..2], true, a), WalletSeen::Other);
        assert_eq!(wallet_seen(d, &both[1..], true, a), WalletSeen::Other);
    }
    // ENS reads the first character-string only: the record split after
    // the resolver names no address to it.
    let (head, tail) = record.split_at("ENS1 dnsname.ens.eth ".len());
    let split = (d.to_string(), 16, format!("\"{head}\" \"{tail}\""));
    assert_eq!(wallet_seen(d, &[split], true, a), WalletSeen::Other);
    // A CNAME's target carrying the record is not the domain carrying it.
    let cname = [
        (d.to_string(), 5, "abc.boxes.losos.cfd.".to_string()),
        txt("abc.boxes.losos.cfd", &record),
    ];
    assert_eq!(wallet_seen(d, &cname, true, a), WalletSeen::Cname);
    assert_eq!(wallet_seen(d, &cname[1..], true, a), WalletSeen::Missing);
}

#[test]
fn a_domain_check_reports_the_wallet_record_without_routing_on_it() {
    let o = opts();
    let v = vouched();
    let a = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
    let c = claim("cloud.example.org", "a");
    let mut seen = good(&o, "cloud.example.org");
    seen.wallet = Some(Ok((
        vec![("cloud.example.org".to_string(), 16, ens_record(a))],
        true,
    )));
    let live = evaluate(&c, Some(&v), Some(a), &o, false, &seen, 200);
    assert!(live.live());
    assert_eq!(live.wallet, Some(WalletSeen::Found));
    // A failed lookup keeps the last word; no wallet clears it.
    seen.wallet = Some(Err("timeout".into()));
    assert_eq!(
        evaluate(&live, Some(&v), Some(a), &o, false, &seen, 300).wallet,
        Some(WalletSeen::Found)
    );
    seen.wallet = None;
    assert_eq!(
        evaluate(&live, Some(&v), None, &o, false, &seen, 300).wallet,
        None
    );
    // The record missing never takes the domain down.
    seen.wallet = Some(Ok((Vec::new(), true)));
    let still = evaluate(&live, Some(&v), Some(a), &o, false, &seen, 400);
    assert!(still.live());
    assert_eq!(still.wallet, Some(WalletSeen::Missing));
}
