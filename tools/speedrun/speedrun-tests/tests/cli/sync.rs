//! Push and pull between a worktree and a bare remote.

use crate::common::*;
use crate::snapshots::{put_file, Shapes};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 6)]
fn a_one_line_edit_syncs_as_a_handful_of_objects() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=256 * 1024),
        ),
        |_cx, (seed, at)| {
            let dir = TempDir::new("sync");
            let a = dir.value().join("a");
            fs::create_dir_all(&a).unwrap();
            ok(&a, &["init"]);
            let big = noise(256 * 1024, seed);
            fs::write(a.join("big.bin"), &big).unwrap();
            ok(&a, &["status"]);
            let bare = dir.value().join("bare");
            let first = count_objects(&ok(&a, &["sync", "push", s(&bare)]));
            // 256 KiB of noise is dozens of chunks; how many depends on the bytes.
            prop_assert!(first > 24, "the first push carries the file: {first}");

            let mut edited = big[..at].to_vec();
            edited.extend_from_slice(b"inserted line\n");
            edited.extend_from_slice(&big[at..]);
            fs::write(a.join("big.bin"), &edited).unwrap();
            ok(&a, &["status"]);
            let second = count_objects(&ok(&a, &["sync", "push", s(&bare)]));
            prop_assert!(second <= 12, "one-line edit synced {second} objects");

            // A clone edits and pushes; the original pulls it.
            let b = dir.value().join("b");
            ok(&a, &["clone", s(&bare), s(&b)]);
            prop_assert_eq!(fs::read(b.join("big.bin")).unwrap(), edited.clone());
            let mut tail = edited.clone();
            tail.extend_from_slice(b"tail line\n");
            fs::write(b.join("big.bin"), &tail).unwrap();
            ok(&b, &["status"]);
            ok(&b, &["sync", "push", s(&bare)]);
            ok(&a, &["sync", "pull", s(&bare)]);
            prop_assert_eq!(fs::read(a.join("big.bin")).unwrap(), tail);
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

/// Every file under `root` but `.speedrun`, with its bytes and
/// whether it is executable.
pub(crate) fn listing(root: &Path) -> Vec<(String, Vec<u8>, bool)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>, bool)>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            if entry.file_name() == ".speedrun" {
                continue;
            }
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                let exec = fs::metadata(&path).unwrap().permissions().mode() & 0o100 != 0;
                out.push((rel, fs::read(&path).unwrap(), exec));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

#[tear_pbt::test(runs = 10)]
fn a_fast_forward_pull_leaves_the_pushed_worktree() {
    // The pushing side deletes, writes and flips exec bits, with paths
    // swapping between file and directory; the pulling side, which
    // never edits, must end with the same files and nothing to record.
    let step = gens::tuple((
        gens::usize_range(0..=Shapes::all().len() - 1),
        gens::u8_range(0..=3),
    ));
    property(gens::vec(step, 1..=6), |_cx, steps| {
        let dir = TempDir::new("ffpull");
        let a = dir.value().join("a");
        fs::create_dir_all(&a).unwrap();
        ok(&a, &["init"]);
        put_file(&a, "keep", "kept\n");
        ok(&a, &["status"]);
        let bare = dir.value().join("bare");
        ok(&a, &["sync", "push", s(&bare)]);
        let b = dir.value().join("b");
        ok(&a, &["clone", s(&bare), s(&b)]);
        for (i, (shape, what)) in steps.iter().enumerate() {
            let rel = Shapes::all()[*shape];
            let path = a.join(rel);
            match what {
                0 if path.is_dir() => fs::remove_dir_all(&path).unwrap(),
                0 if path.is_file() => fs::remove_file(&path).unwrap(),
                0 => {}
                1 => put_file(&a, rel, &format!("A{i:03}\n")),
                2 => put_file(&a, rel, &format!("B{i:03}\n")),
                _ if path.is_file() => {
                    let mode = fs::metadata(&path).unwrap().permissions().mode();
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode ^ 0o111)).unwrap();
                }
                _ => put_file(&a, rel, &format!("A{i:03}\n")),
            }
            ok(&a, &["status"]);
            ok(&a, &["sync", "push", s(&bare)]);
            ok(&b, &["sync", "pull", s(&bare)]);
            prop_assert_eq!(listing(&b), listing(&a), "after step {i}");
            prop_assert!(
                !ok(&b, &["snapshot"]).contains("auto-snapshot"),
                "the pull left edits to record after step {i}"
            );
        }
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
