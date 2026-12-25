use super::*;

#[test]
fn a_cluster_is_started_with_a_fresh_secret_or_joined_with_the_founders() {
    let start = ClusterForm {
        name: "office".into(),
        secret: None,
        peer: None,
    };
    let f = start.file("gw-a", || "ab".repeat(32)).unwrap();
    assert_eq!((f.name().as_str(), f.member().as_str()), ("office", "gw-a"));
    assert_eq!(f.secret().len(), 64);
    assert_eq!(*f.peers(), [] as [std::string::String; 0]);

    let join = ClusterForm {
        name: "office".into(),
        secret: Some("ab".repeat(32)),
        peer: Some("http://gw-a.local:8443/".into()),
    };
    let f = join.file("gw-b", || unreachable!()).unwrap();
    assert_eq!(*f.peers(), ["http://gw-a.local:8443"]);

    for (form, why) in [
        (
            ClusterForm {
                name: "Office!".into(),
                secret: None,
                peer: None,
            },
            "DNS label",
        ),
        (
            ClusterForm {
                name: "office".into(),
                secret: Some("ab".repeat(32)),
                peer: None,
            },
            "both",
        ),
        (
            ClusterForm {
                name: "office".into(),
                secret: Some("short".into()),
                peer: Some("http://gw-a.local:8443".into()),
            },
            "hex line",
        ),
        (
            ClusterForm {
                name: "office".into(),
                secret: Some("ab".repeat(32)),
                peer: Some("javascript:alert(1)".into()),
            },
            "http(s)",
        ),
    ] {
        let err = form.file("gw-b", || "ab".repeat(32)).unwrap_err();
        assert!(err.contains(why), "{err}");
    }
    assert_eq!(member_name("GW-A\n"), "gw-a");
    assert_eq!(member_name("bad_name"), "gateway");
}

fn form() -> UplinkForm {
    UplinkForm {
        id: "acme".into(),
        token: "t0ken".into(),
        registrar_url: "https://register.example.test/".into(),
        tunnel_endpoint: "relay.example.test:2333".into(),
    }
}

#[test]
fn the_form_is_checked_before_anything_is_written() {
    assert_eq!(form().problem(), None);
    let bad = |f: fn(&mut UplinkForm)| {
        let mut x = form();
        f(&mut x);
        x.problem().is_some()
    };
    assert!(bad(|f| f.id = "Not A Label".into()));
    assert!(bad(|f| f.registrar_url = "ftp://x".into()));
    assert!(bad(|f| f.registrar_url = "https://x y".into()));
    assert!(bad(|f| f.registrar_url = "https://me:key@hub.test".into()));
    assert!(bad(|f| f.registrar_url = "https://hub.test/?key=1".into()));
    assert!(bad(|f| f.tunnel_endpoint = "relay".into()));
    assert!(bad(|f| f.tunnel_endpoint = "relay:0".into()));
    assert!(bad(|f| f.tunnel_endpoint = "re lay:1".into()));
    assert!(bad(|f| f.token = "two words".into()));
    assert!(bad(|f| f.token = String::new()));
    assert!(!bad(|f| f.tunnel_endpoint = "[2001:db8::1]:2333".into()));
}

#[tokio::test]
async fn an_uplink_is_written_with_its_tokens_beside_it_and_a_new_hub_drops_the_old_pin() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-uplink-form-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("uplink.json");
    let file_str = file.to_string_lossy().into_owned();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(PIN_FILE), "old hub pin").unwrap();
    write_uplink(&file_str, &form()).await.unwrap();
    let u: UplinkFile = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(*u.registrar_url(), "https://register.example.test");
    assert_eq!(*u.id(), "acme");
    assert_eq!(std::fs::read_to_string(u.token_file()).unwrap(), "t0ken");
    assert_eq!(*u.tunnel_endpoint(), "relay.example.test:2333");
    assert_eq!(Path::new(u.pin_file()), dir.join(PIN_FILE));
    assert!(!dir.join(PIN_FILE).exists(), "the old hub's pin was kept");
    for name in ["uplink.json", TOKEN_FILE] {
        let mode = std::fs::metadata(dir.join(name))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "{name}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
