use super::*;

#[test]
fn the_secret_never_reaches_the_browser_or_a_log() {
    let t = Target::from_input(input(), None).unwrap();
    let public = t.public().to_string();
    assert!(!public.contains("EXAMPLEKEY"));
    assert_eq!(t.public()["hasSecret"], true);
    assert!(!format!("{t:?}").contains("EXAMPLEKEY"));
}

#[test]
fn leaving_the_secret_out_keeps_the_stored_one() {
    let stored = Target::from_input(input(), None).unwrap();
    let again = Target::from_input(
        TargetInput {
            secret_access_key: None,
            bucket: "other-bucket".into(),
            ..input()
        },
        Some(&stored),
    )
    .unwrap();
    assert_eq!(
        again.bucket.secret_access_key,
        stored.bucket.secret_access_key
    );
    assert_eq!(again.bucket.bucket, "other-bucket");
    // With nothing stored, it is required.
    assert!(Target::from_input(
        TargetInput {
            secret_access_key: None,
            ..input()
        },
        None
    )
    .is_err());
}

#[test]
fn plain_http_only_inside_the_owners_network() {
    for ok in [
        "http://192.168.1.20:9000",
        "http://10.0.0.5",
        "http://nas.local:9000",
        "http://[fd00::1]:9000",
        "https://minio.example.org:9000",
    ] {
        let t = TargetInput {
            endpoint: ok.into(),
            ..input()
        };
        assert!(Target::from_input(t, None).is_ok(), "{ok}");
    }
    for bad in [
        "http://s3.amazonaws.com",
        "http://8.8.8.8",
        "ftp://nas.local",
        "https://user@host",
        "https://host/path",
        "https://",
        "s3.amazonaws.com",
    ] {
        let t = TargetInput {
            endpoint: bad.into(),
            ..input()
        };
        assert!(Target::from_input(t, None).is_err(), "{bad}");
    }
}

#[test]
fn nothing_that_could_break_the_environment_file_gets_in() {
    for bad in ["a b", "a\"b", "a\\b", "a$b", "a\nb", ""] {
        let t = TargetInput {
            access_key_id: bad.into(),
            ..input()
        };
        assert!(Target::from_input(t, None).is_err(), "{bad:?}");
    }
    for bad in ["Upper", "ab", "a_b", "-ab"] {
        let t = TargetInput {
            bucket: bad.into(),
            ..input()
        };
        assert!(Target::from_input(t, None).is_err(), "{bad:?}");
    }
    for bad in ["../up", "a/./b", "a//b", "a b"] {
        let t = TargetInput {
            prefix: bad.into(),
            ..input()
        };
        assert!(Target::from_input(t, None).is_err(), "{bad:?}");
    }
}

#[test]
fn a_report_needs_a_snapshot_id() {
    let r = Report::parse(r#"{"time":1700000000,"snapshot":"4f2a9c1e","files":12,"bytes":3400}"#)
        .unwrap();
    assert_eq!(r.snapshot, "4f2a9c1e");
    assert!(Report::parse(r#"{"time":1,"snapshot":""}"#).is_none());
    assert!(Report::parse(r#"{"time":1,"snapshot":"../x"}"#).is_none());
    assert!(Report::parse("not json").is_none());
}

#[test]
fn restics_refusals_are_said_plainly() {
    assert_eq!(
        explain_failure(Kind::Restore, 1, "Fatal: wrong password or no key found"),
        "the recovery code does not open this backup"
    );
    assert_eq!(
        explain_failure(Kind::Backup, 1, "Fatal: unable to open config file: Stat: The Access Key Id you provided does not exist in our records. (InvalidAccessKeyId)"),
        "the bucket refused the keys"
    );
    assert_eq!(
        explain_failure(Kind::Backup, 2, ""),
        "backup failed (exit 2)"
    );
}
