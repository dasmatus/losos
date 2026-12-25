//! The worker of one box, as its machine starts it.

use std::fs::{self, Permissions};
use std::io::{BufRead as _, BufReader};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use losos_registrar::opts::{parse, Mode};

pub(crate) struct Worker(Child);

impl Worker {
    /// The secret the box makes from the file with its token
    /// (`losos-registrar t3code-secret`, modules/t3code/secret.nix).
    fn secret(token: &Path) -> String {
        let words = ["t3code-secret", "--token-file", token.to_str().unwrap()];
        match parse(words.map(String::from).to_vec()) {
            Ok(Mode::T3Secret(opts)) => opts.secret().unwrap().hex(),
            _ => panic!("not the subcommand"),
        }
    }

    /// Start the worker of box `id` at `port`, with the secret of the token
    /// of box `of`. Its agents are shells that know the box's name.
    pub(crate) fn start(folder: &Path, id: &str, of: &str, port: u16) -> Self {
        let (home, agents) = (folder.join(id), folder.join(format!("{id}-agents")));
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&agents).unwrap();
        let agent = agents.join("claude");
        fs::write(&agent, format!("#!/bin/sh\nbox={id}\neval \"$1\"\n")).unwrap();
        fs::set_permissions(&agent, Permissions::from_mode(0o755)).unwrap();
        let secret = folder.join(format!("{id}.secret"));
        let made = Self::secret(&folder.join(format!("{of}.token")));
        fs::write(&secret, made + "\n").unwrap();
        let path = std::env::var("PATH").unwrap();
        let mut worker = Command::new(env!("CARGO_BIN_EXE_losos-t3-worker"))
            .env("PATH", format!("{}:{path}", agents.display()))
            .env("LOSOS_T3_LISTEN", format!("127.0.0.1:{port}"))
            .env("LOSOS_T3_LOOPBACK", "127.0.0.3")
            .env("LOSOS_T3_SECRET_FILE", secret)
            .env("LOSOS_T3_HOME", folder.join("edge"))
            .env("LOSOS_T3_HOME_AT", home)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut line = String::new();
        let mut output = BufReader::new(worker.stdout.take().unwrap());
        output.read_line(&mut line).unwrap();
        assert!(line.starts_with("listening on"), "{line}");
        Self(worker)
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
