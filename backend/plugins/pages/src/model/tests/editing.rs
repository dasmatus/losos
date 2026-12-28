use super::*;

#[test]
fn the_editor_sees_the_default_until_a_save_and_when_it_moves_on() {
    let mut s = Fake::new();
    let got = cmd_get(&mut s, "overview").unwrap();
    assert_eq!(got["custom"], false);
    assert_eq!(got["source"], got["default"]);
    assert_eq!(got["defaultChanged"], false);
    Put::cmd_put(&mut s, "overview", "<Apps />\n", &admin()).unwrap();
    let got = cmd_get(&mut s, "overview").unwrap();
    assert_eq!(got["custom"], true);
    assert_eq!(got["source"], "<Apps />\n");
    assert_eq!(got["defaultChanged"], false);
    assert_eq!(got["history"][0]["message"], "Change the Overview page");
    s.defaults.insert("overview".into(), "<BoxName />\n".into());
    assert_eq!(cmd_get(&mut s, "overview").unwrap()["defaultChanged"], true);
}

#[test]
fn a_reset_removes_the_page_and_keeps_its_history() {
    let mut s = Fake::new();
    Put::cmd_put(&mut s, "settings.storage", "Hello\n\n<Disk />\n", &admin()).unwrap();
    let list = cmd_reset(&mut s, "settings.storage", &admin()).unwrap();
    assert_eq!(list["pages"], json!({}));
    assert!(!s.files.contains_key("settings.storage.mdx"));
    assert!(!s.files.contains_key("defaults/settings.storage.mdx"));
    assert_eq!(
        s.commits[1].1,
        "Put the Storage page back to LosOS's default"
    );
    // A second reset has nothing to commit.
    cmd_reset(&mut s, "settings.storage", &admin()).unwrap();
    assert_eq!(s.commits.len(), 2);
    assert_eq!(
        cmd_get(&mut s, "settings.storage").unwrap()["history"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn the_stylesheet_is_saved_versioned_and_removed() {
    let mut s = Fake::new();
    assert_eq!(cmd_style(&mut s).unwrap(), None);
    let list = cmd_put_style(&mut s, ":root { --accent: red }", &admin()).unwrap();
    assert_eq!(list["style"], "1");
    assert_eq!(
        cmd_style(&mut s).unwrap().as_deref(),
        Some(":root { --accent: red }\n")
    );
    let list = cmd_put_style(&mut s, "body { margin: 0 }", &admin()).unwrap();
    assert_eq!(list["style"], "2");
    let list = cmd_reset_style(&mut s, &admin()).unwrap();
    assert_eq!(list["style"], Value::Null);
    assert_eq!(cmd_style(&mut s).unwrap(), None);
    // An empty stylesheet is none.
    cmd_put_style(&mut s, "a{}", &admin()).unwrap();
    assert_eq!(
        cmd_put_style(&mut s, "  \n", &admin()).unwrap()["style"],
        Value::Null
    );
    assert!(cmd_put_style(&mut s, "a\0", &admin()).is_err());
    assert!(cmd_put_style(&mut s, &"a".repeat(MAX_STYLE + 1), &admin()).is_err());
}

#[test]
fn a_page_blocks_json_dropped_is_left_out_of_the_list() {
    let mut s = Fake::new();
    Put::cmd_put(&mut s, "overview", "<Apps />\n", &admin()).unwrap();
    let mut meta = meta(&mut s);
    meta.pages.insert("gone".into(), Saved::default());
    s.files.insert(META_FILE.into(), meta_text(&meta));
    s.files.insert("gone.mdx".into(), "x".into());
    let list = cmd_list(&mut s).unwrap();
    assert_eq!(list["pages"].as_object().unwrap().len(), 1);
}
