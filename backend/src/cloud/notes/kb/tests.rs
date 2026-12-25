use super::*;
use crate::cloud::Config;

mod http;

fn cloud(on: bool) -> (tempfile::TempDir, Cloud) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::open(
        dir.path(),
        Config {
            knowledge_bases: on,
            ..Config::default()
        },
    )
    .unwrap();
    for who in ["ann", "bob"] {
        cloud.store.ensure_home(who).unwrap();
    }
    (dir, cloud)
}

fn write(cloud: &Cloud, owner: &str, path: &str, text: &str) {
    if let Some(parent) = crate::cloud::store::parent_of(path) {
        if !parent.is_empty() {
            cloud.store.mkdir_all(owner, parent).unwrap();
        }
    }
    cloud
        .store
        .write_bytes(owner, path, text.as_bytes())
        .unwrap();
}

#[test]
fn slugs_are_plain_and_short() {
    assert_eq!(Slugs::slug_for("Garden Notes"), "garden-notes");
    assert_eq!(
        Slugs::slug_for("  Poznámky o záhrade! "),
        "poznamky-o-zahrade"
    );
    assert_eq!(Slugs::slug_for("Über Straße"), "uber-strasse");
    assert_eq!(Slugs::slug_for("***"), "notes");
    assert!(Slugs::slug_for(&"x".repeat(80)).len() <= 48);
    assert!(Slugs::valid_slug("garden-notes-2"));
    assert!(!Slugs::valid_slug("../etc"));
    assert!(!Slugs::valid_slug("A"));
}

#[test]
fn one_site_per_folder_and_unique_addresses() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/a.md", "x");
    write(&cloud, "bob", "Garden/b.md", "x");
    let a = create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    assert_eq!(a.slug, "garden");
    assert_eq!(a.folder.as_deref(), Some("Garden"));
    assert!(matches!(
        create(&cloud.store, "ann", "Garden", "Other", Audience::Box),
        Err(StoreError::Exists)
    ));
    let b = create(&cloud.store, "bob", "Garden", "", Audience::Box).unwrap();
    assert_eq!(b.slug, "garden-2");
    assert_eq!(b.title, "Garden");
    // Nobody changes or stops another person's site.
    assert!(update(&cloud.store, "bob", a.id, Some("Mine"), None).is_err());
    assert!(remove(&cloud.store, "bob", a.id).is_err());
    let a = update(
        &cloud.store,
        "ann",
        a.id,
        Some("Our garden"),
        Some(Audience::Box),
    )
    .unwrap();
    assert_eq!(
        (a.title.as_str(), a.audience, a.slug.as_str()),
        ("Our garden", Audience::Box, "garden")
    );
    assert_eq!(list(&cloud.store, "ann").unwrap().len(), 1);
    remove(&cloud.store, "ann", a.id).unwrap();
    assert_eq!(list(&cloud.store, "ann").unwrap().len(), 0);
}

#[test]
fn the_index_lists_what_the_reader_may_read() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/Beans.md", "Sow beans in May.");
    write(
        &cloud,
        "ann",
        "Garden/Diary.md",
        "---\nprivate: true\n---\nbeans for me",
    );
    write(&cloud, "bob", "Recipes/Soup.md", "Bean soup.");
    create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    create(&cloud.store, "bob", "Recipes", "Recipes", Audience::Box).unwrap();
    let who = Who::build()
        .login("bob".into())
        .name("Bob".into())
        .email(String::new())
        .via(crate::cloud::auth::Via::Header)
        .done();
    let titles = |v: &serde_json::Value| -> Vec<String> {
        v["sites"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["title"].as_str().unwrap().to_owned())
            .collect()
    };
    // Nobody signed in reads the open site only.
    let open = index(&cloud, None, "");
    assert_eq!(titles(&open), ["Garden"]);
    assert_eq!(open["sites"][0]["notes"], 1);
    assert!(open["sites"][0].get("folder").is_none());
    let signed = index(&cloud, Some(&who), "bean");
    assert_eq!(titles(&signed), ["Garden", "Recipes"]);
    assert_eq!(signed["sites"][1]["mine"], true);
    let hits: Vec<&str> = signed["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["path"].as_str().unwrap())
        .collect();
    // The private diary is no hit, though it says beans.
    assert_eq!(hits, ["Beans.md", "Soup.md"]);
}

#[test]
fn a_site_follows_its_folder_and_ends_with_it() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/a.md", "x");
    let s = create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    cloud.store.rename("ann", "Garden", "Yard", false).unwrap();
    assert_eq!(
        by_slug(&cloud.store, &s.slug)
            .unwrap()
            .unwrap()
            .folder
            .as_deref(),
        Some("Yard")
    );
    cloud.store.delete("ann", "Yard", None).unwrap();
    assert_eq!(
        by_slug(&cloud.store, &s.slug).unwrap().unwrap().folder,
        None
    );
}

#[test]
fn private_notes_and_dot_folders_stay_off_the_site() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/Open.md", "# Open\n[[Secret]]");
    write(
        &cloud,
        "ann",
        "Garden/Secret.md",
        "---\npublish: false\n---\nhidden",
    );
    write(
        &cloud,
        "ann",
        "Garden/Diary.md",
        "---\nprivate: true\n---\nhidden",
    );
    write(&cloud, "ann", "Garden/.obsidian/workspace.json", "{}");
    write(&cloud, "ann", "Garden/pic.png", "png");
    let s = create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    let v = published(&cloud, &s).unwrap();
    let notes: Vec<&str> = v.notes().iter().map(|n| n.path().as_str()).collect();
    assert_eq!(notes, ["Open.md"]);
    assert_eq!(*v.root(), "");
    assert_eq!(v.files().len(), 1);
}
