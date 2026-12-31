#![cfg(target_os = "linux")]

use super::Login;

#[test]
fn the_entry_starts_the_program_whatever_its_name() {
    let line = |program: &str| {
        let entry = Login::entry(program);
        let found = entry.lines().find(|line| line.starts_with("Exec="));
        found.unwrap_or_default().to_string()
    };
    assert_eq!(
        line("/home/jana/Apps/LosOS 0.9.AppImage"),
        r#"Exec="/home/jana/Apps/LosOS 0.9.AppImage" --tray"#
    );
    assert_eq!(line("/a/100%/b$c"), r#"Exec="/a/100%%/b\\$c" --tray"#);
}
