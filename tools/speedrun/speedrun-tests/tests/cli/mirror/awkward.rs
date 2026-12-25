//! The history the tests mirror.

use std::fs;
use std::path::PathBuf;

use super::sandbox::{Git, Sandbox};

impl Sandbox {
    /// A history with what a server meets: a merge, an annotated tag and a
    /// light one, a commit whose committer and zones differ from its
    /// author's, one in another encoding, a signature header, a symlink,
    /// an executable, a submodule entry and a ref outside heads and tags,
    /// and `extra` commits of the given lines on a branch `more`.
    pub(super) fn awkward_repo(&self, extra: &[String]) -> PathBuf {
        let root = self.path();
        let work = root.join("work");
        fs::create_dir_all(&work).unwrap();
        Git::new(&work).run(&["init", "-q", "-b", "main"]);
        fs::write(work.join("a.txt"), "one\n").unwrap();
        fs::write(work.join("run.sh"), "#!/bin/sh\n").unwrap();
        std::os::unix::fs::symlink("a.txt", work.join("link")).unwrap();
        Git::new(&work).run(&["add", "."]);
        Git::new(&work).run(&["update-index", "--chmod=+x", "run.sh"]);
        Git::new(&work).run(&["commit", "-qm", "first"]);
        Git::new(&work).run(&["checkout", "-qb", "feature/x"]);
        fs::write(work.join("a.txt"), "one\ntwo\n").unwrap();
        Git::new(&work).run(&["commit", "-qam", "feature ünïcode"]);
        Git::new(&work).run(&["checkout", "-q", "main"]);
        fs::create_dir_all(work.join("d/e")).unwrap();
        fs::write(work.join("d/e/f"), "deep\n").unwrap();
        Git::new(&work).run(&["add", "."]);
        Git::new(&work).run(&["commit", "-qm", "deep"]);
        Git::new(&work).run(&["merge", "-q", "--no-edit", "feature/x"]);
        Git::new(&work).run(&["tag", "-a", "v1", "-m", "release one"]);
        Git::new(&work).run(&["tag", "light", "HEAD~1"]);
        Git::new(&work).run(&[
            "-c",
            "i18n.commitEncoding=ISO-8859-1",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "latin",
        ]);
        // A submodule entry, written into the index by hand.
        Git::new(&work).run(&[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000,1111111111111111111111111111111111111111,vendor/lib",
        ]);
        Git::new(&work).run(&["commit", "-qm", "submodule"]);
        // A signed-looking commit, made with plumbing.
        let tree = Git::new(&work).run(&["rev-parse", "HEAD^{tree}"]);
        let parent = Git::new(&work).run(&["rev-parse", "HEAD"]);
        let body = format!(
            "tree {}\nparent {}\nauthor Ana <ana@example.org> 1700001000 +0545\ncommitter Ben <ben@example.org> 1700002000 -0330\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEz\n -----END PGP SIGNATURE-----\n\nsigned\n",
            tree.trim(),
            parent.trim()
        );
        let signed = Git::new(&work).feed(
            &["hash-object", "-t", "commit", "-w", "--stdin"],
            body.as_bytes(),
        );
        Git::new(&work).run(&["update-ref", "refs/heads/main", signed.trim()]);
        Git::new(&work).run(&["update-ref", "refs/pull/1/head", "feature/x"]);
        if !extra.is_empty() {
            Git::new(&work).run(&["checkout", "-q", "-B", "more", "main"]);
            for (i, line) in extra.iter().enumerate() {
                fs::write(work.join(format!("extra{i}.txt")), format!("{line}\n")).unwrap();
                Git::new(&work).run(&["add", "."]);
                Git::new(&work).run(&["commit", "-qm", &format!("extra {i}")]);
            }
            Git::new(&work).run(&["checkout", "-q", "main"]);
        }
        let bare = root.join("src.git");
        Git::new(root).run(&["clone", "-q", "--mirror", "work", "src.git"]);
        bare
    }
}
