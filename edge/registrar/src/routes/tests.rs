use super::*;

fn key() -> PassKey {
    PassKey::from_bytes(&[7u8; 32])
}

#[test]
fn a_pass_is_good_for_its_box_for_three_hours_and_nothing_else() {
    let k = key();
    let now = 1000 * PASS_EPOCH_SECS + 17;
    let pass = k.issue("mattbox", now);
    assert!(well_formed_pass(&pass), "{pass}");
    assert_eq!(k.verify("mattbox", &pass, now), Some(1000));
    assert_eq!(
        k.verify("mattbox", &pass, now + 2 * PASS_EPOCH_SECS),
        Some(1000)
    );
    assert_eq!(
        k.verify("mattbox", &pass, now + 3 * PASS_EPOCH_SECS),
        None,
        "expired"
    );
    assert_eq!(
        k.verify("mattbox", &pass, now - PASS_EPOCH_SECS),
        None,
        "from the future"
    );
    assert_eq!(k.verify("otherbox", &pass, now), None, "another box");
    assert_eq!(
        PassKey::from_bytes(&[8u8; 32]).verify("mattbox", &pass, now),
        None,
        "another edge's key"
    );
    // An edited epoch does not carry the old tag with it.
    let forged = pass.replacen(".1000.", ".1001.", 1);
    assert_eq!(k.verify("mattbox", &forged, now + PASS_EPOCH_SECS), None);
}

#[test]
fn only_a_pass_shaped_string_is_kept() {
    let tag = "a".repeat(64);
    assert!(well_formed_pass(&format!("v1.12.{tag}")));
    assert!(!well_formed_pass(&format!("v2.12.{tag}")));
    assert!(!well_formed_pass(&format!("v1..{tag}")));
    assert!(!well_formed_pass(&format!("v1.1x.{tag}")));
    assert!(!well_formed_pass(&format!("v1.12.{}", "A".repeat(64))));
    assert!(!well_formed_pass(&format!("v1.12.{}", "a".repeat(63))));
    assert!(!well_formed_pass(&format!("v1.12.{tag}\n")));
    assert!(!well_formed_pass(""));
}

#[tokio::test]
async fn the_key_file_is_made_once_and_read_back() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("losos-pass-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("relay-pass.key");
    let first = PassKey::load_or_create(&path).await.unwrap();
    let pass = first.issue("mattbox", 5 * PASS_EPOCH_SECS);
    let again = PassKey::load_or_create(&path).await.unwrap();
    assert_eq!(again.verify("mattbox", &pass, 5 * PASS_EPOCH_SECS), Some(5));
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    std::fs::write(&path, "not hex").unwrap();
    assert!(PassKey::load_or_create(&path).await.is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_spoke_the_box_left_cannot_take_it_back_with_an_older_pass() {
    let mut b = Bindings::default();
    let now = 100 * PASS_EPOCH_SECS;
    b.record("acme", &HashMap::from([("mattbox".to_string(), 99)]));
    assert_eq!(b.get("mattbox", now).unwrap().spoke, "acme");
    // The box moved to another site and got a newer pass there.
    b.record("home", &HashMap::from([("mattbox".to_string(), 100)]));
    assert_eq!(b.get("mattbox", now).unwrap().spoke, "home");
    // The old site replays what it was given.
    b.record("acme", &HashMap::from([("mattbox".to_string(), 99)]));
    assert_eq!(b.get("mattbox", now).unwrap().spoke, "home");
    // A spoke that stops vouching releases only what it held.
    b.record("acme", &HashMap::new());
    assert_eq!(b.get("mattbox", now).unwrap().spoke, "home");
    b.record("home", &HashMap::new());
    assert!(b.get("mattbox", now).is_none());
    // And a binding ages out with its pass.
    b.record("home", &HashMap::from([("mattbox".to_string(), 100)]));
    assert!(b.get("mattbox", now + 2 * PASS_EPOCH_SECS).is_some());
    assert!(b.get("mattbox", now + 3 * PASS_EPOCH_SECS).is_none());
}

fn set(items: &[&str]) -> HashSet<String> {
    items.iter().map(ToString::to_string).collect()
}

#[test]
fn only_a_mesh_box_bound_to_a_live_spoke_and_not_live_here_gets_rows() {
    let now = 100 * PASS_EPOCH_SECS;
    let mut bindings = Bindings::default();
    bindings.record(
        "acme",
        &HashMap::from([
            ("mattbox".to_string(), 100),
            ("nomesh".to_string(), 100),
            ("direct".to_string(), 100),
            ("gone".to_string(), 100),
        ]),
    );
    let hosts: BTreeMap<String, Vec<String>> = [
        (
            "mattbox",
            vec!["cloud.example.org", "0123456789abcdef.boxes.example.test"],
        ),
        ("nomesh", vec!["nomesh.example.org"]),
        ("direct", vec!["direct.example.org"]),
        ("gone", vec!["gone.example.org"]),
        ("unbound", vec!["unbound.example.org"]),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v.into_iter().map(String::from).collect()))
    .collect();
    let rows = plan(&PlanInput {
        hosts: &hosts,
        direct_live: &set(&["direct"]),
        relayed_live: &set(&["acme.mattbox", "acme.nomesh", "acme.direct", "acme.unbound"]),
        mesh: &set(&["mattbox", "direct", "gone", "unbound"]),
        bindings: &bindings,
        now,
    });
    let keys: Vec<&str> = rows.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            "acme/mattbox/0123456789abcdef.boxes.example.test",
            "acme/mattbox/cloud.example.org",
        ]
    );
    let row = &rows["acme/mattbox/cloud.example.org"];
    assert_eq!(row.service, "acme.mattbox");
    assert_eq!(row.tenant, "mattbox");
}

#[tokio::test]
async fn a_restart_reloads_the_bindings_from_the_table_file() {
    let dir = std::env::temp_dir().join(format!("losos-routes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("relay-routes.json");
    assert_eq!(
        TableFile::load_bindings(&path).await.unwrap(),
        Bindings::default(),
        "no file yet"
    );
    let mut bindings = Bindings::default();
    bindings.record("acme", &HashMap::from([("mattbox".to_string(), 100)]));
    let row = RouteRow {
        domain: "cloud.example.org".to_string(),
        tenant: "mattbox".to_string(),
        spoke: "acme".to_string(),
        service: "acme.mattbox".to_string(),
    };
    let table = BTreeMap::from([(row_key(&row), row)]);
    let text = TableFile::render(&bindings, &table);
    std::fs::write(&path, &text).unwrap();
    assert_eq!(TableFile::load_bindings(&path).await.unwrap(), bindings);
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["bindings"]["mattbox"]["spoke"], "acme");
    assert_eq!(v["routes"][0]["service"], "acme.mattbox");
    std::fs::write(&path, "not json").unwrap();
    assert!(TableFile::load_bindings(&path).await.is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
