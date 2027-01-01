use super::*;

fn key_a() -> &'static str {
    "YAnzHL7JRWo/x93FMEVY1BOFd8DOFGW8pVf6xLYhJ3M="
}
fn key_b() -> &'static str {
    "HIgo9xNzJMWLKASShiTqIybxZ0U3wGLiUeJ1PKf8ykw="
}

/// A fresh directory for one test.
fn scratch() -> PathBuf {
    let mut n = [0u8; 8];
    rand::rng().fill_bytes(&mut n);
    let d = std::env::temp_dir().join(format!("losos-exit-{}", u64::from_le_bytes(n)));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn opts(dir: &Path) -> ExitOpts {
    std::fs::write(dir.join("public.key"), format!("{}\n", key_b())).unwrap();
    ExitOpts {
        dir: dir.to_string_lossy().into_owned(),
        subnet: Addresses::parse_subnet("10.153.0.0/29").unwrap(),
        endpoint: "edge.example:51820".into(),
        public_key_file: dir.join("public.key").to_string_lossy().into_owned(),
        onion_file: None,
        onion_port: 1080,
    }
}

#[test]
fn reads_a_subnet() {
    assert_eq!(
        Addresses::parse_subnet("10.153.0.0/16"),
        Some((Ipv4Addr::new(10, 153, 0, 0), 16))
    );
    assert_eq!(Addresses::parse_subnet("10.153.0.1/16"), None);
    assert_eq!(Addresses::parse_subnet("10.153.0.0/31"), None);
    assert_eq!(Addresses::parse_subnet("10.153.0.0"), None);
}

#[test]
fn knows_a_wireguard_key() {
    assert!(wireguard_key(key_a()));
    assert!(!wireguard_key("not a key"));
    assert!(!wireguard_key(&key_a()[..43]));
}

#[tokio::test]
async fn enrols_keeps_an_address_and_runs_out() {
    let dir = scratch();
    let exit = Exit::new(opts(&dir));
    let a = exit.enrol("desk-a", key_a(), None).await.unwrap();
    assert_eq!(a.address, "10.153.0.2/32");
    assert_eq!(a.server_public_key, key_b());
    assert_eq!(a.socks_username, "desk-a");

    // The same id again, a new key: the same address, a new password.
    let again = exit.enrol("desk-a", key_b(), None).await.unwrap();
    assert_eq!(again.address, a.address);
    assert_ne!(again.socks_password, a.socks_password);
    // Another id may not take that key.
    assert!(matches!(
        exit.enrol("desk-b", key_b(), None).await,
        Err(ExitError::Invalid(_))
    ));

    // A /29 has .2 to .6 for peers.
    for (n, id) in (1u8..).zip(["b", "c", "d", "e"]) {
        let mut key = [0u8; 32];
        key[0] = n;
        let key = base64::engine::general_purpose::STANDARD.encode(key);
        exit.enrol(id, &key, None).await.unwrap();
    }
    let mut key = [7u8; 32];
    key[1] = 9;
    let key = base64::engine::general_purpose::STANDARD.encode(key);
    assert!(matches!(
        exit.enrol("f", &key, None).await,
        Err(ExitError::Full)
    ));

    exit.leave("c").await.unwrap();
    exit.leave("c").await.unwrap();
    assert_eq!(
        exit.enrol("f", &key, None).await.unwrap().address,
        "10.153.0.4/32"
    );
}

#[tokio::test]
async fn keeps_a_preshared_key_for_root_alone_and_forgets_it() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = scratch();
    let exit = Exit::new(opts(&dir));
    let psk = dir.join("preshared").join("desk-a");
    let bad = exit.enrol("desk-a", key_a(), Some("short")).await;
    assert!(matches!(bad, Err(ExitError::Invalid(_))));
    assert!(!psk.exists());

    let a = exit.enrol("desk-a", key_a(), Some(key_b())).await.unwrap();
    assert!(a.preshared);
    assert_eq!(
        std::fs::read_to_string(&psk).unwrap(),
        format!("{}\n", key_b())
    );
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&psk), 0o600);
    assert_eq!(mode(psk.parent().unwrap()), 0o700);
    // peers.json, which exit-socks reads, never holds it.
    let peers = std::fs::read_to_string(dir.join(PEERS_FILE)).unwrap();
    assert!(!peers.contains(key_b()));

    // Enrolling again without one drops it, and so does leaving.
    assert!(!exit.enrol("desk-a", key_a(), None).await.unwrap().preshared);
    assert!(!psk.exists());
    exit.enrol("desk-a", key_a(), Some(key_b())).await.unwrap();
    exit.leave("desk-a").await.unwrap();
    assert!(!psk.exists());
}

#[test]
fn lets_out_only_to_the_internet() {
    for ok in ["1.1.1.1", "93.184.215.14", "2606:4700::1111"] {
        assert!(Internet::contains(ok.parse().unwrap()), "{ok}");
    }
    for no in [
        "127.0.0.1",
        "10.153.0.1",
        "192.168.1.1",
        "172.16.0.1",
        "169.254.169.254",
        "100.64.0.1",
        "0.0.0.0",
        "224.0.0.251",
        "::1",
        "fe80::1",
        "fd00::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        "64:ff9b::a00:1",
        "2002:a00:1::1",
    ] {
        assert!(!Internet::contains(no.parse().unwrap()), "{no}");
    }
}

mod socks;
