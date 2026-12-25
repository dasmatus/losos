//! What an agent can find out about the worker that started it.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use super::stage::Stage;

/// The unit's own variables say where the secret lies.
#[test]
fn an_agent_hears_nothing_of_the_secret() {
    let stage = Stage::new();
    let output = stage.claude("env").output().unwrap();
    let words = String::from_utf8(output.stdout).unwrap();
    assert!(words.contains("HOME="), "{words}");
    for name in ["LOSOS_", "secret", "RUNTIME_DIRECTORY"] {
        assert!(!words.contains(name), "{words}");
    }
}

/// As in the machine: the worker is root and its agents are not. Only root
/// can start it so, and for anybody else this shows nothing.
#[test]
fn an_agent_of_a_worker_that_is_root_can_do_nothing_root_can() {
    if !rustix::process::getuid().is_root() {
        eprintln!("not root: nothing was tested");
        return;
    }
    let stage = Stage::for_user("65534:65534", |folder| {
        let open = Permissions::from_mode(0o777);
        fs::set_permissions(folder.join("worker"), open).unwrap();
        let secret = Permissions::from_mode(0o600);
        fs::set_permissions(folder.join("secret"), secret).unwrap();
    });
    let secret = fs::canonicalize(stage.on_edge("../../secret")).unwrap();
    let worker = stage.worker_id();
    let script = format!(
        "id -u; id -g; id -G; grep -E '^Cap(Inh|Prm|Eff|Amb)' /proc/self/status | \
         sort -u -k2 | cut -f2; cat {} 2>/dev/null || echo closed; \
         cat /proc/{worker}/environ 2>/dev/null || echo closed; \
         for held in /proc/$$/fd/*; do echo \"${{held##*/}} $(readlink $held)\"; done",
        secret.display()
    );
    let output = stage.claude(&script).output().unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert_eq!(errors, "");
    let words = String::from_utf8(output.stdout).unwrap();
    let none = "0000000000000000";
    let start = format!("65534\n65534\n65534\n{none}\nclosed\nclosed\n");
    assert!(words.starts_with(&start), "{words}");
    // The connection to the edge and the worker's port are not handed on.
    // The shell may hold its own script open, which is no socket.
    let sockets = words[start.len()..].lines().filter(|line| {
        let (number, held) = line.split_once(' ').unwrap_or_default();
        !["0", "1", "2"].contains(&number) && held.starts_with("socket:")
    });
    assert_eq!(sockets.count(), 0, "{words}");
}
