use super::*;

#[test]
fn standard_sends_no_class_and_no_thaw() {
    let env = Target::from_input(input(), None).unwrap().env_file();
    assert!(!env.contains("LOSOS_S3_STORAGE_CLASS"), "{env}");
    assert!(!env.contains("LOSOS_S3_THAW"), "{env}");
}

#[test]
fn a_glacier_class_reaches_restic_and_the_browser() {
    for (class, name, thaw) in [
        (StorageClass::GlacierInstant, "GLACIER_IR", false),
        (StorageClass::Glacier, "GLACIER", true),
        (StorageClass::DeepArchive, "DEEP_ARCHIVE", true),
    ] {
        let t = Target::from_input(
            TargetInput {
                storage_class: class,
                ..input()
            },
            None,
        )
        .unwrap();
        let env = t.env_file();
        assert!(
            env.contains(&format!("LOSOS_S3_STORAGE_CLASS={name}\n")),
            "{env}"
        );
        assert_eq!(env.contains("LOSOS_S3_THAW=1\n"), thaw, "{env}");
        assert_eq!(
            t.public()["storageClass"],
            serde_json::to_value(class).unwrap()
        );
    }
}

#[test]
fn glacier_only_on_aws() {
    for ok in [
        "https://s3.amazonaws.com",
        "https://s3.eu-central-1.amazonaws.com",
        "https://s3.dualstack.us-east-1.amazonaws.com",
    ] {
        let t = TargetInput {
            endpoint: ok.into(),
            storage_class: StorageClass::DeepArchive,
            ..input()
        };
        assert!(Target::from_input(t, None).is_ok(), "{ok}");
    }
    for bad in [
        "https://minio.example.org:9000",
        "http://192.168.1.20:9000",
        "https://s3.amazonaws.com.attacker.example",
        "https://fakes3.example.org",
    ] {
        let t = TargetInput {
            endpoint: bad.into(),
            storage_class: StorageClass::Glacier,
            ..input()
        };
        assert!(Target::from_input(t, None).is_err(), "{bad}");
    }
}

#[test]
fn a_target_saved_before_the_choice_reads_as_standard() {
    let old = r#"{"endpoint":"https://s3.example.org","bucket":"b-1","accessKeyId":"AKID","secretAccessKey":"s"}"#;
    let t: Target = serde_json::from_str(old).unwrap();
    assert_eq!(t.bucket.storage_class, StorageClass::Standard);
    let input: TargetInput = serde_json::from_str(
        r#"{"endpoint":"https://s3.amazonaws.com","bucket":"b-1","accessKeyId":"AKID","storageClass":"deepArchive"}"#,
    )
    .unwrap();
    assert_eq!(input.storage_class, StorageClass::DeepArchive);
}

#[test]
fn a_target_is_trimmed_and_named_for_restic() {
    let t = Target::from_input(input(), None).unwrap();
    assert_eq!(t.bucket.endpoint, "https://s3.eu-central-1.amazonaws.com");
    assert_eq!(t.bucket.prefix, "kitchen-box");
    assert_eq!(
        t.repository(),
        "s3:https://s3.eu-central-1.amazonaws.com/losos-backups/kitchen-box"
    );
    let env = t.env_file();
    assert!(env.contains("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY\n"));
    assert!(env.contains("AWS_DEFAULT_REGION=eu-central-1\n"));
}
