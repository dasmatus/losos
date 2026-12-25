use super::*;

fn edge_answer() -> &'static str {
    r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs"}"#
}

#[test]
fn the_edge_is_a_pin_of_its_own_and_its_claim_goes_into_persist() {
    let edge = edge_tang(
        &EdgeKey::address("https://register.example/").unwrap(),
        edge_answer(),
    )
    .unwrap();
    assert!(edge.required);
    assert_eq!(
        edge.url,
        "https://register.example/tang/0123456789abcdef0123456789abcdef"
    );
    // The edge alone: the TPM2 AND the edge.
    let policy: serde_json::Value =
        serde_json::from_str(&ClevisPolicy::new(std::slice::from_ref(&edge)).0).unwrap();
    assert_eq!(policy["t"], 2);
    assert_eq!(policy["pins"]["tang"][0]["url"], edge.url.as_str());
    assert!(policy["pins"].get("sss").is_none());
    // With a home server too, all three: a box carried away fails the
    // home server, and a box reported stolen fails the edge.
    let both = vec![home_tang(), edge.clone()];
    let policy: serde_json::Value = serde_json::from_str(&ClevisPolicy::new(&both).0).unwrap();
    assert_eq!(policy["t"], 3);
    assert_eq!(policy["pins"]["sss"]["t"], 1);
    assert_eq!(
        policy["pins"]["sss"]["pins"]["tang"][0]["url"],
        "http://tang.lan:7500"
    );
    assert_eq!(policy["pins"]["tang"].as_array().unwrap().len(), 1);

    let o = Options {
        tpm: true,
        tang: both,
        ..opts()
    };
    let acts = plan_install(&o, &targets()).unwrap().0;
    let install = acts
        .iter()
        .position(|a| matches!(a, Step::Install(..)))
        .unwrap();
    let claim = acts
        .iter()
        .position(|a| {
            matches!(a, Step::CopySecret(src, dst)
                if src == &PathBuf::from("/etc/keys/tang-edge.json")
                    && dst == &PathBuf::from("/mnt/persist/etc/keys/tang-edge.json"))
        })
        .unwrap();
    assert!(claim < install);
    let target = acts
        .iter()
        .find_map(|a| match a {
            Step::WriteFile(_, t) => Some(t.clone()),
            _ => None,
        })
        .unwrap();
    assert!(target.contains(
        "    { url = \"https://register.example/tang/0123456789abcdef0123456789abcdef\"; thumbprint = \"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs\"; edge = true; }\n"
    ));
    // A box without the edge carries no claim.
    let o = Options {
        tpm: true,
        tang: vec![home_tang()],
        ..opts()
    };
    assert!(!plan_install(&o, &targets())
        .unwrap()
        .0
        .iter()
        .any(|a| matches!(a, Step::CopySecret(src, _) if src.ends_with("tang-edge.json"))));
    // One edge.
    let o = Options {
        tpm: true,
        tang: vec![edge.clone(), edge],
        ..opts()
    };
    assert!(plan_install(&o, &targets()).is_err());
}

#[test]
fn an_edge_answer_that_could_end_a_string_is_refused() {
    for bad in [
        r#"{"id":"../../x","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY-Nk7-c6Qssa5xtbGs"}"#,
        r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"short"}"#,
        r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"0_JX_0smhrUKXWw8gE19kBbQBY\"; x"}"#,
        "not json",
    ] {
        assert!(edge_tang("https://r.example", bad).is_err(), "{bad}");
    }
}

#[test]
fn tang_arguments_are_checked_like_the_option() {
    assert_eq!(home_tang().url, "http://tang.lan:7500");
    for bad in [
        "http://tang.lan:7500",
        "tang.lan#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
        "http://#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
        "http://tang.lan\"; x = 1;#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
        "http://tang.lan/${x}#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk",
        "http://tang.lan#short",
        "http://tang.lan#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7Xy\"",
    ] {
        assert!(parse_tang(bad).is_err(), "{bad}");
    }
}
