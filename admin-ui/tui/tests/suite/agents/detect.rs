//! Finding the tools on a computer, and asking about each.

use super::{desk, ZED};
use losos::agents::companion;

#[test]
fn the_tools_are_found_by_their_programs_and_their_folders() {
    let d = desk(&["claude", "codex"]);
    d.write(".config/zed/settings.json", ZED);
    std::fs::create_dir_all(d.path(".cursor")).unwrap();
    let r = d.client.run(&["agents"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    for name in ["Claude Code", "Codex", "Cursor", "Zed"] {
        assert!(r.out().contains(name), "{name} missing:\n{}", r.out());
    }
    for name in ["Gemini CLI", "VS Code", "opencode", "Windsurf"] {
        assert!(!r.out().contains(name), "{name} is not here:\n{}", r.out());
    }
    assert!(r.out().contains("not yet"), "{}", r.out());
    assert!(r.out().contains("losos agents install"), "{}", r.out());
    // Looking writes nothing and runs no tool.
    assert_eq!(d.read(".config/zed/settings.json"), ZED);
    assert_eq!(d.log(), "");

    // The installer's one line names them, and says nothing once the
    // companion is in one.
    let hint = d.client.run(&["agents", "hint"], "");
    assert!(
        hint.out().contains("Claude Code, Codex, Cursor, Zed"),
        "{}",
        hint.out()
    );
    let none = desk(&[]);
    assert_eq!(*none.client.run(&["agents", "hint"], "").out(), "");
    let listed = none.client.run(&["agents"], "");
    assert!(listed.out().contains("No AI tool"), "{}", listed.out());
}

#[test]
fn each_tool_is_asked_about_and_a_no_leaves_it_alone() {
    let d = desk(&["claude"]);
    d.write(".config/zed/settings.json", ZED);
    // Claude Code comes first in the list, then Zed.
    let r = d.client.run(&["agents", "install"], "y\nn\n");
    assert_eq!(r.code(), 0, "{}\n{}", *r.out(), *r.err());
    assert!(
        r.err()
            .contains("Put the LosOS companion in Claude Code? [y/N]"),
        "{}",
        r.err()
    );
    assert!(
        r.err().contains("Put the LosOS companion in Zed? [y/N]"),
        "{}",
        r.err()
    );
    assert!(r.out().contains("is in Claude Code"), "{}", r.out());
    assert!(!r.out().contains("is in Zed"), "{}", r.out());
    assert_eq!(d.read(".config/zed/settings.json"), ZED);

    // No to everything: no sign-in, nothing kept, nothing written.
    let d = desk(&["claude"]);
    d.write(".config/zed/settings.json", ZED);
    let r = d.client.run(&["agents", "install"], "n\n");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("Nothing was changed."), "{}", r.out());
    assert!(!r.out().contains("LosOS Login"), "{}", r.out());
    assert_eq!(d.host.login().lock().unwrap().polls(), 0);
    assert_eq!(d.log(), "");
    assert_eq!(d.read(".config/zed/settings.json"), ZED);
    assert_eq!(companion::list(d.keychain.as_ref()).unwrap().len(), 0);
}
