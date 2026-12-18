use super::*;

#[test]
fn nextclouds_trash_lands_in_the_trash_with_its_time_and_place() {
    let data = tempfile::tempdir().unwrap();
    let dump = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let bin = data.path().join("notshared/files_trashbin/files");
    fs::create_dir_all(bin.join("Old folder.d1760000000")).unwrap();
    fs::write(bin.join("Old folder.d1760000000/a.txt"), b"aaaa").unwrap();
    fs::write(bin.join("draft.odt.d1760000500"), b"draft").unwrap();
    fs::write(
        dump.path().join("files_trash.json"),
        serde_json::json!([
            {"user": "notshared", "id": "draft.odt", "timestamp": "1760000500", "location": "Documents"},
            {"user": "notshared", "id": "Old folder", "timestamp": "1760000000", "location": "."}
        ])
        .to_string(),
    )
    .unwrap();
    let cloud = Cloud::open(root.path(), Config::default()).unwrap();
    let n = trash(&cloud, data.path(), dump.path()).unwrap();
    assert_eq!(n["notshared"], 2);
    let mut t = cloud.store.trash("notshared").unwrap();
    t.sort_by_key(|x| x.deleted);
    assert_eq!(t[0].original, "Old folder");
    assert!(t[0].dir);
    assert_eq!(t[0].size, 4);
    assert_eq!(t[1].original, "Documents/draft.odt");
    assert_eq!(t[1].deleted, 1_760_000_500);
    // It can come back.
    cloud.store.ensure_home("notshared").unwrap();
    cloud.store.mkdir_all("notshared", "Documents").unwrap();
    let e = cloud.store.restore("notshared", t[1].id, None).unwrap();
    assert_eq!(e.path, "Documents/draft.odt");
}

#[test]
fn nextclouds_app_passwords_keep_working() {
    let dump = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let secret = "s3cr3t+/=";
    let token = "AbCdEfGhIj".repeat(7) + "Kl";
    let user_made = "Abcde-Fghij-Klmno-Pqrst-Uvwxy";
    let hash = |t: &str| crate::cloud::util::sha512_hex(format!("{t}{secret}").as_bytes());
    fs::write(
        dump.path().join("authtoken.json"),
        serde_json::json!([
            {"uid": "notshared", "login_name": "notshared", "name": "Pixel 8", "token": hash(&token), "type": 1, "expires": null, "last_activity": 1_760_000_000},
            {"uid": "notshared", "login_name": "notshared", "name": "Laptop", "token": hash(user_made), "type": 1},
            {"uid": "notshared", "login_name": "notshared", "name": "Firefox session", "token": hash("session"), "type": 0}
        ])
        .to_string(),
    )
    .unwrap();
    let php = dump.path().join("config.php");
    fs::write(
        &php,
        format!(
            "<?php\n$CONFIG = array (\n  'instanceid' => 'oc123',\n  'secret' => '{secret}',\n);\n"
        ),
    )
    .unwrap();
    assert_eq!(
        config_secret(&fs::read_to_string(&php).unwrap()).as_deref(),
        Some(secret)
    );
    let cloud = Cloud::open(root.path(), Config::default()).unwrap();
    let n = passwords(&cloud, dump.path(), &php).unwrap();
    assert_eq!(n["notshared"], 2);
    let basic = |u: &str, p: &str| {
        use base64::Engine;
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{u}:{p}"))
        )
    };
    let ok = |p: &str| {
        cloud
            .auth
            .identify(&cloud.store, None, None, None, Some(&basic("notshared", p)))
            .is_ok()
    };
    assert!(ok(&token));
    assert!(ok(user_made));
    assert!(!ok("session"), "a browser session is not an app password");
    assert!(
        cloud
            .auth
            .identify(&cloud.store, None, None, None, Some(&basic("eva", &token)))
            .is_err(),
        "only for its own login"
    );
    let names: Vec<String> = crate::cloud::auth::Auth::app_passwords(&cloud.store, "notshared")
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert!(names.contains(&"Pixel 8".to_owned()));
}
