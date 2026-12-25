//! Tests of what the shim finds out on the edge.

mod links;

use std::fs;
use std::net::TcpListener;

use losos_t3_core::{FilePath, Sort};

use super::lineage::Lineage;
use super::project::Project;

#[test]
fn a_port_counts_only_when_a_parent_listens_on_it() {
    let own = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = own.local_addr().unwrap().port();
    // This process listens, which is not one of its own parents.
    assert!(!Lineage::find().listens(port));
    assert!(!Lineage::find().listens(1));
}

#[test]
fn the_project_is_the_tree_below_home() {
    let name = format!("losos-t3-project-{}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    fs::create_dir_all(folder.join("home/plain/deep")).unwrap();
    fs::create_dir_all(folder.join("home/tree/src")).unwrap();
    fs::create_dir_all(folder.join("outside/.git")).unwrap();
    fs::create_dir(folder.join("home/tree/.git")).unwrap();
    let folder = fs::canonicalize(folder).unwrap();
    let path = |name: &str| FilePath::new(format!("{}/{name}", folder.display())).unwrap();
    let home = path("home");
    let found = |name: &str| -> Vec<(FilePath, Sort)> {
        let roots = Project::of(&home, &path(name));
        let each = roots.iter().map(|root| (root.path().clone(), root.sort()));
        each.collect()
    };
    assert_eq!(found("home/tree/src"), [(path("home/tree"), Sort::Project)]);
    assert_eq!(found("home/tree"), [(path("home/tree"), Sort::Project)]);
    let deep = "home/plain/deep";
    assert_eq!(found(deep), [(path(deep), Sort::Project)]);
    for nothing in ["home", "outside", "home/missing"] {
        assert_eq!(found(nothing), []);
    }
    fs::remove_dir_all(&folder).unwrap();
}
