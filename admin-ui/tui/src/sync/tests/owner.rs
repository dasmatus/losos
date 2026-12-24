//! One folder never holds the files of two accounts or two boxes.

use super::pair::Pair;
use crate::computer::Credential;
use crate::sync::Pass;

#[test]
fn another_account_never_gets_the_files_of_the_first() {
    let pair = Pair::new();
    pair.write("diary.md", "eva's own");
    pair.sync().unwrap();
    let evas = pair.folder();
    let bob = Credential {
        user: "bob".into(),
        ..pair.cloud.credential()
    };
    let before = pair.cloud.shelf().calls.len();
    for fresh in [false, true] {
        if fresh {
            evas.forget().unwrap();
        }
        let pass = Pass {
            folder: &evas,
            credential: &bob,
            pin: None,
            device: "thinkpad",
        };
        let refused = pass.settle(|_| {}).unwrap_err();
        assert_eq!(refused.code, "losos::sync::person");
    }
    assert_eq!(pair.cloud.shelf().calls.len(), before);
}

#[test]
fn each_account_goes_back_to_its_own_folder() {
    let pair = Pair::new();
    pair.sync().unwrap();
    let evas = pair.folder();
    assert_eq!(evas.of_person("eva").unwrap(), evas);
    let bobs = evas.of_person("bob/../x").unwrap();
    assert_eq!(bobs.at, pair.dir.path().join("LosOS (bob----x)"));
    // The box's folder is his now, and hers is still known.
    assert_eq!(pair.folder(), bobs);
    assert_eq!(evas.of_person("bob/../x").unwrap(), bobs);
    assert_eq!(bobs.of_person("eva").unwrap(), evas);
    assert_eq!(pair.folder(), evas);
}

#[cfg(unix)]
#[test]
fn a_link_to_the_folder_of_another_box_is_that_folder() {
    use std::fs;
    use std::path::Path;

    use crate::sync::Folder;

    let dir = tempfile::tempdir().unwrap();
    let (records, real) = (dir.path().join("records"), dir.path().join("LosOS"));
    let link = dir.path().join("link");
    let within = |url: &str, at: &Path| Folder::within(&records, url, Some(at), &real);
    let code = |folder: crate::problem::Result<Folder>| match folder {
        Ok(_) => "",
        Err(problem) => problem.code,
    };
    let own = within("https://a.local", &real).unwrap();
    let credential = Credential {
        url: "https://a.local".into(),
        user: "eva".into(),
        secret: String::new(),
        location: String::new(),
    };
    crate::sync::base::Base::default()
        .turned(&credential.url, &credential.user, &own.at)
        .save(&own.state)
        .unwrap();
    fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    for at in [
        &real,
        &link,
        &link.join("not/there/yet"),
        &dir.path().into(),
    ] {
        assert_eq!(code(within("https://b.local", at)), "losos::sync::folder");
    }
    assert_eq!(code(within("https://b.local", &dir.path().join("b"))), "");
    assert_eq!(code(within("https://a.local", &link)), "");
}
