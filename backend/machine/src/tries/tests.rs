use super::Tries;
use losos_machine_core::Paths;
use std::path::Path;

#[test]
fn an_image_gets_three_tries_and_a_made_disk_forgets_them() {
    let folder = std::env::temp_dir().join(format!("losos-tries-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let paths = Paths::on(&folder.display().to_string());
    let tries = Tries { paths: &paths };
    std::fs::write(paths.fetched(), "broken").expect("a download");
    for _ in 0..3 {
        std::fs::write(paths.draft(), "half").expect("a draft");
        tries.left().expect("still tried");
        assert!(!Path::new(&paths.draft()).exists() && Path::new(&paths.fetched()).exists());
        tries.begin().expect("counted");
    }
    let why = tries.left().expect_err("given up").to_string();
    assert!(why.contains("in 3 tries"), "{why}");
    assert!(!Path::new(&paths.fetched()).exists());

    tries.done();
    assert!(tries.left().is_ok());
    let _ = std::fs::remove_dir_all(&folder);
}
