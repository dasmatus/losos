//! One folder never holds the files of two accounts or two boxes.

use super::pair::Pair;
#[cfg(unix)]
use crate::computer::Credential;
use crate::sync::base::Base;
use crate::sync::{Folder, Pass};

#[test]
fn another_account_never_gets_the_files_of_the_first() {
    let pair = Pair::new();
    pair.write("diary.md", "eva's own");
    pair.sync().unwrap();
    let evas = pair.folder();
    let bob = pair.cloud().credential().with_user("bob".into());
    let before = pair.cloud().shelf().calls().len();
    for fresh in [false, true] {
        if fresh {
            evas.forget().unwrap();
        }
        let pass = Pass::build()
            .folder(&evas)
            .credential(&bob)
            .pin(None)
            .device("thinkpad")
            .done();
        let refused = pass.settle(|_| {}).unwrap_err();
        assert_eq!(refused.code(), "losos::sync::person");
    }
    assert_eq!(pair.cloud().shelf().calls().len(), before);
}

#[test]
fn each_account_goes_back_to_its_own_folder() {
    let pair = Pair::new();
    pair.sync().unwrap();
    let evas = pair.folder();
    assert_eq!(evas.of_person("eva").unwrap(), evas);
    let bobs = evas.of_person("bob/../x").unwrap();
    assert_eq!(*bobs.at(), pair.dir().path().join("LosOS (bob----x)"));
    // The box's folder is his now, and hers is still known.
    assert_eq!(pair.folder(), bobs);
    assert_eq!(evas.of_person("bob/../x").unwrap(), bobs);
    assert_eq!(bobs.of_person("eva").unwrap(), evas);
    assert_eq!(pair.folder(), evas);
}

#[test]
fn a_first_pass_that_is_killed_still_says_whose_files_these_are() {
    let pair = Pair::new();
    for name in ["a.txt", "b.txt", "c.txt"] {
        pair.set(name, "eva's own");
    }
    let killed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let folder = pair.folder();
        let credential = pair.cloud().credential();
        let pass = Pass::build()
            .folder(&folder)
            .credential(&credential)
            .pin(None)
            .device("thinkpad")
            .done();
        pass.settle(|status| assert!(status.done() < 2, "the power is out"))
    }));
    assert!(killed.is_err() && pair.read("a.txt").is_some());
    let bobs = pair.folder().of_person("bob").unwrap();
    assert_eq!(*bobs.at(), pair.dir().path().join("LosOS (bob)"));
}

#[test]
fn a_folder_somebody_moved_away_from_is_still_theirs() {
    let pair = Pair::new();
    pair.write("diary.md", "eva's own");
    pair.sync().unwrap();
    let old = pair.folder();
    let moved = old
        .clone()
        .with_at(pair.dir().path().join("Documents/LosOS"));
    let pass = |folder: &Folder, user: &str| {
        let credential = pair.cloud().credential().with_user(user.into());
        let pass = Pass::build()
            .folder(folder)
            .credential(&credential)
            .pin(None)
            .device("thinkpad")
            .done();
        pass.settle(|_| {}).map_err(|problem| problem.code())
    };
    pass(&moved, "eva").unwrap();
    assert_eq!(pass(&old, "bob"), Err("losos::sync::person"));
    let bobs = old.of_person("bob").unwrap();
    assert_eq!(*bobs.at(), pair.dir().path().join("LosOS (bob)"));
    // The drive with it is not plugged in, and it is hers all the same.
    let away = pair.dir().path().join("away");
    std::fs::rename(old.at(), &away).unwrap();
    assert_eq!(old.of_person("bob").unwrap(), bobs);
    assert_eq!(pass(&old, "bob"), Err("losos::sync::person"));
    std::fs::rename(&away, old.at()).unwrap();
    // She may go back to it, and then it is hers as before.
    let own = bobs.of_person("eva").unwrap();
    assert_eq!(*own.at(), *moved.at());
    pass(&old, "eva").unwrap();
    assert_eq!(pass(&moved, "bob"), Err("losos::sync::person"));
}

#[test]
fn an_account_waits_for_the_one_that_is_synced_now() {
    let pair = Pair::new();
    pair.write("a.txt", "one");
    pair.sync().unwrap();
    let evas = pair.folder();
    let record = std::fs::read(evas.state().join("base.json")).unwrap();
    {
        let _held = evas.lock().unwrap();
        let refused = evas.of_person("bob").unwrap_err();
        assert_eq!(refused.code(), "losos::sync::running");
    }
    let after = std::fs::read(evas.state().join("base.json")).unwrap();
    assert_eq!(after, record);
    evas.of_person("bob").unwrap();
}

#[test]
fn a_folder_another_record_claims_is_not_given_out() {
    let pair = Pair::new();
    pair.sync().unwrap();
    let evas = pair.folder();
    // Another box has it, though it is not on the disk now.
    let claimed = pair.dir().path().join("LosOS (bob)");
    let records = evas.state().parent().unwrap();
    Base::default()
        .turned("https://b.local", "bob", &claimed)
        .save(&records.join("another"))
        .unwrap();
    let bobs = evas.of_person("bob").unwrap();
    assert_eq!(*bobs.at(), pair.dir().path().join("LosOS (bob 2)"));
    // Two logins that read the same as a folder's name.
    let one = evas.of_person("a.b").unwrap();
    let other = evas.of_person("a-b").unwrap();
    assert_ne!(*one.at(), *other.at());
    // One that was given out before is refused once another box has it.
    Base::default()
        .turned("https://b.local", "bob", bobs.at())
        .save(&records.join("another"))
        .unwrap();
    let refused = evas.of_person("bob").unwrap_err();
    assert_eq!(refused.code(), "losos::sync::folder");
}

#[cfg(unix)]
#[test]
fn a_link_to_the_folder_of_another_box_is_that_folder() {
    use std::fs;
    use std::path::Path;

    let dir = tempfile::tempdir().unwrap();
    let (records, real) = (dir.path().join("records"), dir.path().join("LosOS"));
    let link = dir.path().join("link");
    let within = |url: &str, at: &Path| Folder::within(&records, url, Some(at), &real);
    let code = |folder: crate::problem::Result<Folder>| match folder {
        Ok(_) => "",
        Err(problem) => problem.code(),
    };
    let own = within("https://a.local", &real).unwrap();
    let credential = Credential::build()
        .url("https://a.local".into())
        .user("eva".into())
        .secret(String::new())
        .location(String::new())
        .done();
    Base::default()
        .turned(credential.url(), credential.user(), own.at())
        .save(own.state())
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
