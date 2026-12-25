use super::SqliteFile;
use std::path::{Path, PathBuf};

#[test]
fn only_a_plain_path_inside_the_folder_is_kept() {
    let fallback = Path::new("/var/lib/losos-login/sessions.sqlite3");
    let kept = |path: &str| {
        SqliteFile::inside(PathBuf::from(path), fallback)
            .path()
            .to_owned()
    };
    assert_eq!(
        kept("/var/lib/losos-login/other.sqlite3"),
        Path::new("/var/lib/losos-login/other.sqlite3")
    );
    for refused in [
        "/etc/shadow",
        "/var/lib/losos-login/../x",
        "relative.sqlite3",
        "/var/lib/losos-login-evil/x",
    ] {
        assert_eq!(kept(refused), fallback, "{refused}");
    }
}
