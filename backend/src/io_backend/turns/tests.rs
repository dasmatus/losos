//! A real `/etc/nixos` and a server that holds the push until it is told to
//! let it through, as a new box's first copy keeps one waiting for minutes.
//! It refuses the push after a minute, so a command that waits for the push
//! fails the test instead of hanging it.

use crate::config_repo::RepoConfig;
use crate::io_backend::{IoLosos, Paths};
use crate::losos::Losos;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

struct SlowServer {
    dir: tempfile::TempDir,
    backend: IoLosos,
    repo: RepoConfig,
}

impl SlowServer {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::from_env();
        paths.config_dir = dir.path().join("nixos");
        paths.state_dir = dir.path().join("state");
        paths.overrides_file = paths.config_dir.join("modules/overrides.nix");
        std::fs::create_dir_all(&paths.state_dir).unwrap();
        std::fs::create_dir_all(paths.config_dir.join("modules")).unwrap();
        std::fs::write(paths.config_dir.join("modules/overrides.nix"), "_: { }\n").unwrap();
        Self::git(&paths.config_dir, &["init", "-q", "-b", "master"]);
        let bare = dir.path().join("server.git");
        std::fs::create_dir(&bare).unwrap();
        Self::git(&bare, &["init", "-q", "--bare"]);
        let hook = format!(
            "#!/bin/sh\ntouch {0}/started\nfor _ in $(seq 600); do\n[ -e {0}/go ] && exit 0\nsleep 0.1\ndone\nexit 1\n",
            dir.path().display()
        );
        crate::io_backend::atomic_write(&bare.join("hooks/pre-receive"), hook.as_bytes()).unwrap();
        let executable = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(bare.join("hooks/pre-receive"), executable).unwrap();
        let repo = RepoConfig::build()
            .owner("local".to_string())
            .name("losos-config".to_string())
            .git_url(String::new())
            .token_file(String::new())
            .remote_url(Some(bare.display().to_string()))
            .done();
        Self {
            dir,
            backend: IoLosos::new(paths),
            repo,
        }
    }

    fn git(at: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn sync(&self) {
        self.backend.sync_with(Some(&self.repo)).unwrap();
    }

    fn state(&self) -> String {
        self.backend
            .serialized(Losos::load_sync_report)
            .unwrap()
            .unwrap()
            .state()
            .to_string()
    }

    fn wait_for_the_push(&self) {
        let asked = Instant::now();
        while !self.dir.path().join("started").exists() {
            assert!(asked.elapsed() < Duration::from_secs(30), "no push came");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn let_it_through(&self) {
        std::fs::write(self.dir.path().join("go"), "").unwrap();
    }
}

#[test]
fn a_command_runs_while_the_push_does_and_a_second_push_does_not() {
    let server = SlowServer::new();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| server.sync());
        server.wait_for_the_push();

        // Both come back with the first push still held by the server.
        assert_eq!(server.state(), "waiting");
        let committed = server.backend.serialized(|appliance| {
            appliance.write_overrides("_: { losos.hostName = \"box2\"; }\n")?;
            appliance.config_commit("Change hostName", "")
        });
        server.sync();
        let still_waiting = server.state();
        let running = !first.is_finished();

        server.let_it_through();
        first.join().unwrap();
        assert!(committed.unwrap().is_some());
        assert!(running);
        assert_eq!(still_waiting, "waiting");
        assert_eq!(server.state(), "ok");
    });
    // The commit made meanwhile goes with the next one.
    server.sync();
    let sent = server.backend.serialized(|appliance| {
        let head = appliance.config_head()?.unwrap();
        let remote = appliance.config_fetch(&server.repo.remote(), head.branch())?;
        Ok(remote == Some(head.sha().clone()))
    });
    assert!(sent.unwrap());
}
