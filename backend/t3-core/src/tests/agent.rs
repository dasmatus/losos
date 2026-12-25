use std::prelude::v1::*;

use super::Some as Test;
use crate::{Agent, Environment, FilePath, Sort};

struct Words;

impl Words {
    fn of(words: &[&str]) -> Vec<String> {
        words.iter().map(ToString::to_string).collect()
    }
}

#[test]
fn the_shim_knows_which_agent_it_is_by_its_name() {
    assert_eq!(Agent::of_program("/run/x/codex"), Some(Agent::Codex));
    assert_eq!(Agent::of_program("claude"), Some(Agent::Claude));
    assert_eq!(Agent::of_program("bin/opencode"), Some(Agent::Opencode));
    assert_eq!(Agent::of_program("codex/sh"), None);
}

#[test]
fn only_a_plain_question_for_the_version_is_one() {
    assert!(Agent::asks_version(&Words::of(&["--version"])));
    assert!(!Agent::asks_version(&Words::of(&["app-server"])));
    assert!(!Agent::asks_version(&Words::of(&["exec", "--version"])));
}

#[test]
fn opencodes_port_is_read_in_both_spellings() {
    let port = |words: &[&str]| Agent::Opencode.port(&Words::of(words));
    assert_eq!(
        port(&["serve", "--hostname=127.0.0.1", "--port=4096"]),
        Some(4096)
    );
    assert_eq!(port(&["serve", "--port", "5000"]), Some(5000));
    assert_eq!(port(&["serve", "--port=0"]), None);
    assert_eq!(port(&["serve"]), None);
    assert_eq!(Agent::Codex.port(&Words::of(&["--port=4096"])), None);
}

#[test]
fn the_keys_hold_opencode_together_and_let_codex_spread() {
    let project = Test::path("/home/coder/a");
    assert_eq!(Agent::Claude.key(Some(&project)), "/home/coder/a claude");
    assert_eq!(Agent::Claude.key(None), "");
    assert_eq!(Agent::Codex.key(Some(&project)), "");
    assert_eq!(
        Agent::Opencode.key(Some(&project)),
        Agent::Opencode.key(None)
    );
}

#[test]
fn an_agents_own_folders_follow_its_environment() {
    let home = Test::path("/home/coder");
    let paths = |agent: Agent, name: &'static str, value: &'static str| -> Vec<String> {
        agent
            .folders(&home, |asked| (asked == name).then(|| value.to_string()))
            .expect("folders")
            .iter()
            .map(|root| root.path().shown())
            .collect()
    };
    assert_eq!(paths(Agent::Codex, "", ""), ["/home/coder/.codex"]);
    assert_eq!(
        paths(Agent::Codex, "CODEX_HOME", "/home/coder/.t3/shadow/"),
        ["/home/coder/.t3/shadow", "/home/coder/.codex"]
    );
    assert_eq!(
        paths(Agent::Claude, "CLAUDE_CONFIG_DIR", ""),
        ["/home/coder/.claude", "/home/coder/.claude.json"]
    );
    assert_eq!(
        paths(Agent::Opencode, "XDG_DATA_HOME", "/home/coder/data"),
        [
            "/home/coder/.config/opencode",
            "/home/coder/data/opencode",
            "/home/coder/.local/state/opencode"
        ]
    );
    assert!(Agent::Codex
        .folders(&home, |_| Some("../x".to_string()))
        .is_err());
    let settings = Agent::Claude.folders(&home, |_| None).expect("folders");
    assert_eq!(settings[1].sort(), Sort::File);
    assert_eq!(
        settings[1].path(),
        &FilePath::new("/home/coder/.claude.json").expect("path")
    );
}

#[test]
fn the_edges_own_variables_stay_there() {
    for name in [
        "PATH",
        "HOME",
        "LD_PRELOAD",
        "NIX_PATH",
        "LOSOS_X",
        "",
        "A=B",
    ] {
        assert!(!Environment::travels(name), "{name}");
    }
    for name in [
        "CODEX_HOME",
        "OPENCODE_SERVER_PASSWORD",
        "TERM",
        "ANTHROPIC_BASE_URL",
    ] {
        assert!(Environment::travels(name), "{name}");
    }
}
