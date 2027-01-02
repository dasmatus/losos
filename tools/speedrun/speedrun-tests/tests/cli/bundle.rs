//! `bundle create` and `bundle extract`: a tree as one file and back.

use crate::common::*;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 6)]
fn a_bundle_gives_back_every_file_and_no_repository() {
    let size = gens::usize_range(0..=60_000);
    property(
        (size, gens::u64_range(0..=u64::MAX)),
        |_cx, (size, seed)| {
            let dir = TempDir::new("bundle");
            let tree = dir.value().join("tree");
            let body = noise(size, seed);
            write(&tree.join("deep/er/big.bin"), &body);
            write(&tree.join("copy.bin"), &body);
            write(&tree.join("run.sh"), "#!/bin/sh\n");
            fs::set_permissions(tree.join("run.sh"), fs::Permissions::from_mode(0o755)).unwrap();
            symlink("deep/er/big.bin", tree.join("link")).unwrap();
            // A snapshot leaves out ignored files; a bundle is all of them.
            write(&tree.join(".gitignore"), "kept\n");
            write(&tree.join("kept/file"), "kept\n");
            write(&tree.join(".git/HEAD"), "ref: refs/heads/main\n");

            ok(dir.value(), &["bundle", "create", "tree", "one"]);
            ok(dir.value(), &["bundle", "create", "tree", "two"]);
            let (one, two) = (dir.value().join("one"), dir.value().join("two"));
            prop_assert!(fs::read(&one).unwrap() == fs::read(two).unwrap());
            prop_assert!(!dir.value().join("one.objects").exists());

            ok(dir.value(), &["bundle", "extract", "one", "out"]);
            let out = dir.value().join("out");
            prop_assert!(fs::read(out.join("deep/er/big.bin")).unwrap() == body);
            prop_assert!(fs::read(out.join("copy.bin")).unwrap() == body);
            prop_assert_eq!(read(&out.join("kept/file")), "kept\n");
            let mode = fs::metadata(out.join("run.sh")).unwrap().permissions();
            prop_assert_eq!(mode.mode() & 0o777, 0o755);
            let target = fs::read_link(out.join("link")).unwrap();
            prop_assert_eq!(s(&target), "deep/er/big.bin");
            prop_assert!(!out.join(".speedrun").exists() && !out.join(".git").exists());
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn a_damaged_bundle_writes_nothing() {
    property(
        (gens::u64_range(0..=u64::MAX), gens::bool()),
        |_cx, (at, cut)| {
            let dir = TempDir::new("bundle-bad");
            write(&dir.value().join("tree/file"), noise(9_000, at));
            ok(dir.value(), &["bundle", "create", "tree", "one"]);
            let path = dir.value().join("one");
            let mut raw = fs::read(&path).unwrap();
            let place = usize::try_from(at % raw.len() as u64).unwrap();
            if cut {
                raw.truncate(place);
            } else {
                raw[place] ^= 1;
            }
            fs::write(&path, raw).unwrap();
            let tried = run(dir.value(), &["bundle", "extract", "one", "out"]);
            prop_assert!(!tried.status.success(), "byte {place} went unnoticed");
            prop_assert!(!dir.value().join("out").exists());
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 1)]
fn a_bundle_is_not_written_over_files() {
    property(gens::bool(), |_cx, _| {
        let dir = TempDir::new("bundle-full");
        write(&dir.value().join("tree/file"), "new\n");
        write(&dir.value().join("out/file"), "old\n");
        ok(dir.value(), &["bundle", "create", "tree", "one"]);
        let tried = run(dir.value(), &["bundle", "extract", "one", "out"]);
        prop_assert!(!tried.status.success());
        prop_assert_eq!(read(&dir.value().join("out/file")), "old\n");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
