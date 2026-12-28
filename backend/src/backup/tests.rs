use super::*;

mod buckets;
mod checks;

fn input() -> TargetInput {
    TargetInput {
        endpoint: "https://s3.eu-central-1.amazonaws.com/".into(),
        bucket: "losos-backups".into(),
        prefix: "/kitchen-box/".into(),
        region: "eu-central-1".into(),
        access_key_id: "AKIAIOSFODNN7EXAMPLE".into(),
        secret_access_key: Some("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into()),
        storage_class: StorageClass::Standard,
    }
}

#[test]
fn bought_storage_is_a_rest_repository_with_no_secret_in_the_file() {
    let t = Target::on_mesh("ord_ab12", "https://register.example.org/").unwrap();
    assert_eq!(
        t.repository(),
        "rest:https://register.example.org/market/storage/ord_ab12/"
    );
    let env = t.env_file();
    assert_eq!(
        env,
        "RESTIC_REPOSITORY=rest:https://register.example.org/market/storage/ord_ab12/\nLOSOS_DOOR_ORDER=ord_ab12\n"
    );
    assert_eq!(Target::secret_from_env(&env), None);
    assert_eq!(t.public()["bought"]["order"], "ord_ab12");
    assert_eq!(t.public()["hasSecret"], false);
    // It survives the file it is kept in.
    let back: Target = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
    assert_eq!(back, t);
    for (order, edge) in [
        ("ord_AB", "https://register.example.org"),
        ("lst_ab", "https://register.example.org"),
        ("ord_ab", "http://register.example.org"),
        ("ord_ab", "https://register.example.org/x"),
        ("ord_ab", "https://user@register.example.org"),
    ] {
        assert!(Target::on_mesh(order, edge).is_err(), "{order} {edge}");
    }
}

#[test]
fn a_closed_door_is_named() {
    assert_eq!(
        explain_failure(
            Kind::Restore,
            1,
            "Fatal: unable to open repository: unexpected HTTP response (401): 401 Unauthorized"
        ),
        "the edge does not open this storage to this recovery code"
    );
}
