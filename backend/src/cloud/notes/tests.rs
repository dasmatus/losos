use super::*;
use crate::cloud::Config;

fn cloud() -> (tempfile::TempDir, Cloud) {
    let dir = tempfile::tempdir().unwrap();
    let cloud = Cloud::open(dir.path(), Config::default()).unwrap();
    cloud.store.ensure_home("ann").unwrap();
    (dir, cloud)
}

fn write(cloud: &Cloud, path: &str, text: &str) {
    if let Some(parent) = crate::cloud::store::parent_of(path) {
        if !parent.is_empty() {
            cloud.store.mkdir_all("ann", parent).unwrap();
        }
    }
    cloud
        .store
        .write_bytes("ann", path, text.as_bytes())
        .unwrap();
}

#[test]
fn a_vault_lists_notes_and_files_but_not_dot_folders() {
    let (_d, cloud) = cloud();
    write(&cloud, "Vault/Home.md", "# Home\n[[Ideas]] #start\n");
    write(
        &cloud,
        "Vault/Sub/Ideas.md",
        "---\naliases: [Thoughts]\n---\n![[pic.png]]",
    );
    write(
        &cloud,
        "Vault/Plan.note",
        "# Plan\n<Callout>[[Home]]</Callout> #mdx\n",
    );
    write(&cloud, "Vault/pic.png", "png");
    write(&cloud, "Vault/.obsidian/app.json", "{}");
    write(&cloud, "Vault/.trash/Old.md", "old");
    write(&cloud, "Elsewhere.md", "not in the vault");
    let cache = Cache::default();
    let v = vault(&cloud, &cache, "ann", "Vault").unwrap();
    let notes: Vec<&str> = v.notes().iter().map(|n| n.path().as_str()).collect();
    assert_eq!(notes, ["Home.md", "Plan.note", "Sub/Ideas.md"]);
    assert_eq!(v.files().len(), 1);
    assert_eq!(*v.files()[0].path(), "pic.png");
    assert_eq!(*v.folders(), ["Sub"]);
    assert_eq!(*v.notes()[0].scanned().tags(), ["start"]);
    assert_eq!(*v.notes()[1].scanned().tags(), ["mdx"]);
    assert_eq!(*v.notes()[1].scanned().links()[0].target(), "Home");
    assert_eq!(*v.notes()[2].scanned().aliases(), ["Thoughts"]);
    // Read again only when the note changes.
    let first = v.notes()[0].scanned().clone();
    let again = vault(&cloud, &cache, "ann", "Vault").unwrap();
    assert!(Arc::ptr_eq(&first, again.notes()[0].scanned()));
    write(&cloud, "Vault/Home.md", "#changed");
    let changed = vault(&cloud, &cache, "ann", "Vault").unwrap();
    assert_eq!(*changed.notes()[0].scanned().tags(), ["changed"]);
}

#[test]
fn canvases_are_listed_with_their_links() {
    let (_d, cloud) = cloud();
    write(
        &cloud,
        "V/Map.canvas",
        r#"{"nodes":[{"id":"a","type":"file","file":"Notes/Home.md","x":0,"y":0,"width":1,"height":1},{"id":"b","type":"text","text":"See [[Ideas]]","x":0,"y":0,"width":1,"height":1}],"edges":[]}"#,
    );
    let v = vault(&cloud, &Cache::default(), "ann", "V").unwrap();
    assert!(v.notes().is_empty());
    let links: Vec<&str> = v.canvases()[0]
        .scanned()
        .links()
        .iter()
        .map(|l| l.target().as_str())
        .collect();
    assert_eq!(links, ["Notes/Home.md", "Ideas"]);
}

#[test]
fn the_vault_is_the_folder_holding_dot_obsidian() {
    let (_d, cloud) = cloud();
    write(&cloud, "Work/Vault/.obsidian/app.json", "{}");
    write(&cloud, "Work/Vault/Sub/Note.md", "x");
    write(&cloud, "Loose/Note.md", "x");
    assert_eq!(
        vault_root(&cloud, "ann", "Work/Vault/Sub/Note.md").as_deref(),
        Some("Work/Vault")
    );
    assert_eq!(
        vault_root(&cloud, "ann", "Work/Vault").as_deref(),
        Some("Work/Vault")
    );
    assert_eq!(vault_root(&cloud, "ann", "Loose/Note.md"), None);
}

#[test]
fn paths_inside_a_vault() {
    assert_eq!(inside("a/b.md").as_deref(), Some("a/b.md"));
    assert_eq!(inside("/a//b.md/").as_deref(), Some("a/b.md"));
    assert_eq!(inside("../x.md"), None);
    assert_eq!(inside(".obsidian/app.json"), None);
    assert_eq!(inside(""), None);
}

#[test]
fn the_whole_home_is_a_vault_too() {
    let (_d, cloud) = cloud();
    write(&cloud, "a.md", "x");
    let v = vault(&cloud, &Cache::default(), "ann", "").unwrap();
    assert_eq!(*v.notes()[0].path(), "a.md");
    assert_eq!(*v.name(), "");
}

#[test]
fn a_file_is_no_vault() {
    let (_d, cloud) = cloud();
    write(&cloud, "a.md", "x");
    assert!(matches!(
        vault(&cloud, &Cache::default(), "ann", "a.md"),
        Err(StoreError::Conflict)
    ));
}

#[test]
fn search_finds_lines_with_every_word_names_first() {
    let (_d, cloud) = cloud();
    write(&cloud, "V/Garden plan.md", "nothing here");
    write(
        &cloud,
        "V/Log.md",
        "The garden plan is late\nplan\nGarden PLAN again",
    );
    let v = vault(&cloud, &Cache::default(), "ann", "V").unwrap();
    let hits = Found::search(&cloud, &v, "ann", "garden plan");
    let got: Vec<(&str, usize)> = hits.iter().map(|h| (h.path().as_str(), h.line())).collect();
    assert_eq!(got, [("Garden plan.md", 0), ("Log.md", 0), ("Log.md", 2)]);
    assert!(Found::search(&cloud, &v, "ann", "  ").is_empty());
}

#[test]
fn a_packed_canvas_is_listed_with_its_links() {
    use crate::office::archive::{pack_plain, Kind};
    if std::process::Command::new("xz")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let (_d, cloud) = cloud();
    write(&cloud, "V/Home.md", "Home");
    let text = r#"{"nodes":[{"type":"text","text":"See [[Ideas]]"}]}"#;
    let packed = pack_plain(Kind::Canvas, "Map", text, &mut |_| None).unwrap();
    cloud
        .store
        .write_bytes("ann", "V/Map.canvasx", &packed)
        .unwrap();
    let v = vault(&cloud, &Cache::default(), "ann", "V").unwrap();
    assert_eq!(v.canvases().len(), 1);
    assert_eq!(*v.canvases()[0].scanned().links()[0].target(), "Ideas");
}
