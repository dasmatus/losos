//! An account that asks for a folder inside somebody else's gets one outside.

use std::path::Path;

use super::pair::Pair;
use crate::sync::base::Base;
use crate::sync::Folder;

/// The box's folder, but at `at`.
fn moved(folder: &Folder, at: &Path) -> Folder {
    folder.clone().with_at(at.to_path_buf())
}

#[test]
fn a_folder_inside_somebody_elses_is_not_given_out() {
    let pair = Pair::new();
    pair.sync().unwrap();
    let evas = pair.folder();
    for (inside, user) in [("work", "bob"), ("work/deep/er", "jana")] {
        let own = moved(&evas, &evas.at().join(inside))
            .of_person(user)
            .unwrap();
        let name = format!("LosOS ({user})");
        assert_eq!(*own.at(), pair.dir().path().join(name));
        assert_eq!(own.of_person("eva").unwrap(), evas);
    }
}

#[test]
fn an_account_is_refused_when_every_place_is_somebodys() {
    let pair = Pair::new();
    let evas = pair.folder();
    let root = evas.at().ancestors().last().unwrap();
    let base = Base::default().turned(pair.cloud().url(), "eva", root);
    base.save(evas.state()).unwrap();
    let refused = evas.of_person("bob").unwrap_err();
    assert_eq!(refused.code(), "losos::sync::folder");
    assert_eq!(*Base::load(evas.state()).user(), "eva");
}

#[cfg(unix)]
#[test]
fn a_link_in_another_boxs_folder_leads_to_neither() {
    let pair = Pair::new();
    pair.sync().unwrap();
    let evas = pair.folder();
    let theirs = pair.dir().path().join("Office");
    std::fs::create_dir_all(&theirs).unwrap();
    std::os::unix::fs::symlink(evas.at(), theirs.join("link")).unwrap();
    let records = evas.state().parent().unwrap();
    let base = Base::default().turned("https://b.local", "bob", &theirs);
    base.save(&records.join("another")).unwrap();
    let own = moved(&evas, &theirs.join("link/work")).of_person("bob");
    assert_eq!(*own.unwrap().at(), pair.dir().path().join("Office (bob)"));
}
