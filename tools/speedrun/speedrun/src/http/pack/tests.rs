use super::Pack;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Object, TreeEntry};

fn tree(names: &[&str]) -> Vec<u8> {
    let entry = |name: &&str| {
        TreeEntry::build()
            .name((*name).to_string())
            .mode(speedrun_core::object::Mode::File)
            .id(ObjectId::new([7; 32]))
            .done()
    };
    Object::Tree(names.iter().map(entry).collect()).encode()
}

#[test]
fn a_tree_may_not_lead_a_checkout_out_of_its_folder() {
    assert!(Pack::check_names(&tree(&["README.md", "src", ".gitignore"])).is_ok());
    for bad in [
        &[".."][..],
        &["."],
        &[""],
        &["a/b"],
        &[".git"],
        &[".GIT"],
        &["x", "x"],
    ] {
        assert!(Pack::check_names(&tree(bad)).is_err(), "{bad:?}");
    }
}

#[test]
fn a_header_that_claims_gigabytes_holds_only_what_arrived() {
    let dir = std::env::temp_dir().join(format!("srp1-claim-{}", std::process::id()));
    let mut store = crate::repo::FsStore::new_known_empty(&dir);
    let mut pack = b"SRP1".to_vec();
    pack.extend([1u8; 32]);
    pack.extend(u32::MAX.to_be_bytes());
    pack.extend(b"abc");
    assert!(Pack::read(&mut store, &mut pack.as_slice()).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
