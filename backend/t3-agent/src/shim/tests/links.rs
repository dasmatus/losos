//! An agent can write any path into its project's `.git` file and put a
//! symlink anywhere. Neither brings another folder into a session.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use losos_t3_core::{FilePath, Sort};

use crate::shim::project::Project;

/// A home folder of its own for one test.
struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let name = format!("losos-t3-links-{name}-{}", std::process::id());
        let place = std::env::temp_dir().join(name);
        fs::create_dir_all(&place).unwrap();
        Self(fs::canonicalize(place).unwrap())
    }

    fn path(&self, name: &str) -> FilePath {
        FilePath::new(self.0.join(name).display().to_string()).unwrap()
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn found(&self, name: &str) -> Vec<(FilePath, Sort)> {
        let home = FilePath::new(self.0.display().to_string()).unwrap();
        let roots = Project::of(&home, &self.path(name));
        let each = roots.iter().map(|root| (root.path().clone(), root.sort()));
        each.collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_git_file_that_names_a_folder_which_does_not_lead_back_is_not_followed() {
    let place = Place::new("claim");
    place.write(".t3/keys", "T3 Code's own");
    place.write("other/.git/config", "[core]\n\tbare = false\n");
    // What it leads to can name a third folder in turn.
    place.write("site/fake/commondir", "../../.t3");
    place.write("site/fake/gitdir", "../.git");
    for claim in ["../.t3", "../other/.git", "fake"] {
        place.write("site/.git", &format!("gitdir: {claim}\n"));
        let own = [(place.path("site"), Sort::Project)];
        assert_eq!(place.found("site"), own, "{claim}");
    }
}

#[test]
fn a_worktree_and_a_submodule_lead_back() {
    let place = Place::new("back");
    place.write("main/.git/worktrees/one/commondir", "../..\n");
    let tree = ".t3/worktrees/main/one";
    let back = format!("../../../../{tree}/.git\n");
    place.write("main/.git/worktrees/one/gitdir", &back);
    let there = place.path("main/.git/worktrees/one").shown();
    place.write(&format!("{tree}/.git"), &format!("gitdir: {there}\n"));
    let git = |name: &str| (place.path(name), Sort::Git);
    let wanted = [(place.path(tree), Sort::Project), git("main/.git")];
    assert_eq!(place.found(tree), wanted);

    let settings = "[core]\n\tworktree = ../../../part\n";
    place.write("main/.git/modules/part/config", settings);
    place.write("main/part/.git", "gitdir: ../.git/modules/part\n");
    let wanted = [
        (place.path("main/part"), Sort::Project),
        git("main/.git/modules/part"),
    ];
    assert_eq!(place.found("main/part"), wanted);
}

#[test]
fn a_symlink_to_a_hidden_folder_is_no_project() {
    let place = Place::new("hidden");
    place.write(".t3/userdata/keys", "T3 Code's own");
    place.write(".ssh/key", "a key");
    place.write("site/file", "");
    for hidden in [".ssh", ".t3/userdata", ".t3"] {
        let link = place.0.join("site/part");
        symlink(place.0.join(hidden), &link).unwrap();
        assert_eq!(place.found("site/part"), [], "{hidden}");
        fs::remove_file(link).unwrap();
    }
}

/// Reading `/dev/zero` to its end takes all the memory there is.
#[test]
fn git_files_that_never_end_are_not_read() {
    let place = Place::new("endless");
    place.write("site/.git/HEAD", "ref: refs/heads/main\n");
    symlink("/dev/zero", place.0.join("site/.git/index")).unwrap();
    assert_eq!(place.found("site"), [(place.path("site"), Sort::Project)]);
    place.write("part/own/keep", "");
    place.write("part/.git", "gitdir: own\n");
    symlink("/dev/zero", place.0.join("part/own/config")).unwrap();
    assert_eq!(place.found("part"), [(place.path("part"), Sort::Project)]);
}
