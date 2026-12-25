//! Checks and the artifact cache.

use crate::common::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tear_pbt::prelude::*;

pub(crate) fn fake_tool(dir: &Path, name: &str, script: &str) -> String {
    let fakebin = dir.join("fakebin");
    fs::create_dir_all(&fakebin).unwrap();
    let tool = fakebin.join(name);
    fs::write(&tool, script).unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    format!(
        "{}:{}",
        fakebin.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[tear_pbt::test(runs = 6)]
fn check_runs_only_the_relevant_suites_and_replays_green_ones() {
    property(
        (gens::alphanumeric().min_len(1).max_len(8), gens::bool()),
        |cx, (module, with_notes)| {
            let dir = TempDir::new("check");
            ok(dir.value(), &["init"]);
            let path = fake_tool(dir.value(), "ruff", "#!/bin/sh\necho fake-ruff-ok\n");
            write(&dir.value().join("pyproject.toml"), "[tool.ruff]\n");
            write(&dir.value().join(format!("{module}.py")), "x = 1\n");
            if with_notes {
                cx.collect("with a Markdown change");
                write(&dir.value().join("notes.md"), "# notes\n");
            }
            let first = run_env(dir.value(), &["check"], &[("PATH", &path)]);
            prop_assert!(
                first.status.success(),
                "{}",
                String::from_utf8_lossy(&first.stderr)
            );
            let out = String::from_utf8_lossy(&first.stdout).into_owned();
            prop_assert!(out.contains("python-ruff"), "{out}");
            prop_assert!(
                !out.contains("rust-test"),
                "a Python change runs no Rust: {out}"
            );

            let second = run_env(dir.value(), &["check"], &[("PATH", &path)]);
            let out = String::from_utf8_lossy(&second.stdout).into_owned();
            prop_assert!(
                out.contains("cached"),
                "the second run hits the cache: {out}"
            );
            prop_assert!(out.contains("fake-ruff-ok"), "cached output replays: {out}");
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn cargo_jobs_share_a_target_dir_in_the_cache() {
    property(gens::alphanumeric().min_len(1).max_len(8), |_cx, name| {
        let dir = TempDir::new("cargoenv");
        ok(dir.value(), &["init"]);
        let path = fake_tool(
            dir.value(),
            "cargo",
            "#!/bin/sh\nif [ \"$1\" = test ]; then printf %s \"$CARGO_TARGET_DIR\" > cargo-target-env.txt; fi\necho fake-cargo-ok\n",
        );
        write(
            &dir.value().join("Cargo.toml"),
            format!("[package]\nname=\"x{name}\"\nversion=\"0.1.0\"\nedition=\"2021\"\n"),
        );
        write(&dir.value().join("lib.rs"), "pub fn x() {}\n");
        let out = run_env(dir.value(), &["check"], &[("PATH", &path)]);
        prop_assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let recorded = read(&dir.value().join("cargo-target-env.txt"));
        prop_assert!(recorded.contains(".speedrun/cache/cargo"), "{recorded:?}");
        prop_assert!(Path::new(&recorded).is_dir(), "target dir created: {recorded}");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn cached_artifacts_come_back_for_their_key_only() {
    let content = gens::alphanumeric().min_len(1).max_len(16);
    property(
        (content.clone(), content.clone(), content),
        |_cx, (lock1, lock2, code)| {
            assume!(lock1 != lock2);
            let dir = TempDir::new("artifacts");
            ok(dir.value(), &["init"]);
            write(&dir.value().join("bun.lock"), &lock1);
            write(&dir.value().join("node_modules/pkg/index.js"), &code);
            let key = ok(dir.value(), &["cache", "key", "bun.lock"])
                .trim()
                .to_string();
            ok(
                dir.value(),
                &["cache", "put", "nm", "--key", &key, "node_modules"],
            );
            fs::remove_dir_all(dir.value().join("node_modules")).unwrap();
            ok(dir.value(), &["cache", "get", "nm", "--key", &key, "."]);
            prop_assert_eq!(read(&dir.value().join("node_modules/pkg/index.js")), code);
            prop_assert!(ok(dir.value(), &["cache", "list"]).contains("nm"));

            // Another lockfile is another key: a miss, not stale data.
            write(&dir.value().join("bun.lock"), &lock2);
            let key2 = ok(dir.value(), &["cache", "key", "bun.lock"])
                .trim()
                .to_string();
            prop_assert_ne!(&key2, &key);
            let out = run(dir.value(), &["cache", "get", "nm", "--key", &key2, "."]);
            prop_assert!(!out.status.success(), "a changed lockfile must miss");
        },
    )
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
