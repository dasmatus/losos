//! Which files count as test code as a whole.

use std::path::PathBuf;

use crate::test_code::TestCode;
use crate::workspace::Workspace;

fn crate_in(dir: &std::path::Path) -> Workspace {
    let json = serde_json::json!({
        "workspace_root": dir,
        "packages": [{
            "name": "sample",
            "manifest_path": dir.join("Cargo.toml"),
            "targets": [{ "kind": ["bin"], "src_path": dir.join("src/main.rs") }],
        }],
    });
    serde_json::from_value(json).expect("a workspace")
}

#[test]
fn cfg_test_modules_and_the_tests_folder_are_test_code() {
    let dir = std::env::temp_dir().join(format!("losos-rules-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src/part")).expect("folders");
    let main = dir.join("src/main.rs");
    std::fs::write(&main, "mod part;\n#[cfg(test)]\nmod tests;\nfn main() {}\n").expect("main");
    let part = dir.join("src/part.rs");
    std::fs::write(&part, "#[cfg(test)]\nmod checks;\nmod real;\n").expect("part");
    let workspace = crate_in(&dir);
    let found = TestCode::find(&workspace, &[main.clone(), part]);
    std::fs::remove_dir_all(&dir).expect("cleanup");
    assert!(found.contains(&dir.join("src/tests.rs")));
    assert!(found.contains(&dir.join("src/tests/helpers.rs")));
    assert!(found.contains(&dir.join("src/part/checks.rs")));
    assert!(found.contains(&dir.join("tests/common/mod.rs")));
    assert!(!found.contains(&dir.join("src/part/real.rs")));
    assert!(!found.contains(&main));
    assert!(!found.contains(&PathBuf::from("/elsewhere/tests.rs")));
}
