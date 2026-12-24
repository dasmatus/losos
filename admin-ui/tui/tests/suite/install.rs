//! install.ts, bundled and run the way its users run it: bun packs the
//! TypeScript into install.mjs (the same step CI's tui job publishes;
//! .github/workflows/ci.yml) and node executes the bundle with a fake curl
//! that serves files from a folder and a fake uname, so every branch runs
//! without the network or a real download.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sha2::{Digest, Sha256};

mod signed;

/// The published program: its version, and for `agents hint` whatever
/// `FAKE_HINT` says, as the real one names the AI tools it found.
const PROGRAM: &str = "#!/bin/sh\n\
    [ \"$1 $2\" = \"agents hint\" ] && { [ -n \"$FAKE_HINT\" ] && echo \"$FAKE_HINT\"; exit 0; }\n\
    echo 'losos 9.9.9'\n";

struct Fake {
    dir: tempfile::TempDir,
    install_mjs: PathBuf,
}

fn write_exe(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    #[cfg(unix)]
    {
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

impl Fake {
    /// The program's file on the release.
    fn name() -> &'static str {
        "losos-linux-x86_64-v9.9.9"
    }

    fn new() -> Fake {
        Self::with_key("No key yet.")
    }

    fn with_key(key: &str) -> Fake {
        let dir = tempfile::tempdir().unwrap();
        let name = Self::name();
        let install_mjs = Self::bundle(&dir.path().join("script"), key);
        // The releases as GitHub lists and serves them. The newest carries no
        // program, as a release does while its build still runs.
        let served = dir.path().join("served");
        fs::create_dir_all(&served).unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let sum = hex::encode(Sha256::digest(PROGRAM));
        fs::write(
            served.join("releases"),
            format!(
                "[{{\"tag_name\":\"v9.9.10\",\"assets\":[]}},\
                 {{\"tag_name\":\"v9.9.9\",\"assets\":[{{\"name\":\"{name}\"}}]}}]"
            ),
        )
        .unwrap();
        fs::write(served.join(name), PROGRAM).unwrap();
        fs::write(
            served.join(format!("{name}.sha256")),
            format!("{sum}  {name}\n"),
        )
        .unwrap();
        // curl -fsSL --proto '=https' --tlsv1.2 -o <file> <url>
        write_exe(
            &bin.join("curl"),
            "#!/bin/sh\n\
             for a; do last=$a; done\n\
             while [ $# -gt 0 ]; do [ \"$1\" = -o ] && out=$2; shift; done\n\
             path=${last%%\\?*}; path=${path##*/}\n\
             echo \"$last\" >> \"$FAKE_SERVED/requests\"\n\
             [ -f \"$FAKE_SERVED/$path\" ] || exit 22\n\
             cp \"$FAKE_SERVED/$path\" \"$out\"\n",
        );
        write_exe(
            &bin.join("uname"),
            "#!/bin/sh\ncase \"$1\" in -s) echo \"${FAKE_OS:-Linux}\";; -m) echo \"${FAKE_ARCH:-x86_64}\";; esac\n",
        );
        // The suite may run as root; a fake id keeps it out of /usr/local/bin.
        write_exe(&bin.join("id"), "#!/bin/sh\necho \"${FAKE_UID:-1000}\"\n");
        write_exe(
            &bin.join("sudo"),
            "#!/bin/sh\necho sudo was called >&2\nexit 99\n",
        );
        Fake { dir, install_mjs }
    }

    /// The bundle of the .ts beside this test, as CI's tui job builds it,
    /// carrying `key` in place of the repository's release key.
    fn bundle(dir: &Path, key: &str) -> PathBuf {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        fs::create_dir_all(dir).unwrap();
        fs::copy(source.join("install.ts"), dir.join("install.ts")).unwrap();
        fs::write(dir.join("release-key.pem"), key).unwrap();
        let bundle = dir.join("losos-install.mjs");
        let out = Command::new("bun")
            .args(["build", "--target=node", "--outfile"])
            .arg(&bundle)
            .arg(dir.join("install.ts"))
            .output()
            .expect("bun is on the PATH: the installer tests bundle install.ts with it");
        assert!(
            out.status.success() && bundle.exists(),
            "bun build --target=node failed for install.ts: {}",
            text(&out.stderr)
        );
        bundle
    }

    fn served(&self) -> PathBuf {
        self.dir.path().join("served")
    }

    fn run(&self, env: &[(&str, &str)]) -> Output {
        self.run_script(&self.install_mjs, env)
    }

    fn run_script(&self, script: &Path, env: &[(&str, &str)]) -> Output {
        let mut cmd = Command::new("node");
        cmd.arg(script)
            .env_clear()
            .env(
                "PATH",
                format!("{}:{}", self.dir.path().join("bin").display(), real_path()),
            )
            .env("HOME", self.dir.path().join("home"))
            .env("FAKE_SERVED", self.served());
        for (k, v) in env {
            cmd.env(k, v);
        }
        cmd.output().unwrap()
    }
}

/// The fakes go first; the rest (node itself, sha checking happens in node)
/// is this machine's own, wherever it keeps them.
fn real_path() -> String {
    std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into())
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn installs_into_local_bin_after_checking_the_checksum() {
    let fake = Fake::new();
    let r = fake.run(&[]);
    let (out, err) = (text(&r.stdout), text(&r.stderr));
    assert!(r.status.success(), "{err}");
    let installed = fake.dir.path().join("home/.local/bin/losos");
    assert_eq!(fs::read_to_string(installed).unwrap(), PROGRAM);
    assert!(
        out.contains("matches") && out.contains("losos 9.9.9"),
        "{out}"
    );
    assert!(out.contains("not on your PATH"), "{out}");
    assert!(!out.contains("AI tools"), "{out}");
    assert!(!err.contains("sudo"));
    let requests = fs::read_to_string(fake.served().join("requests")).unwrap();
    let name = Fake::name();
    assert_eq!(
        requests,
        format!(
            "https://api.github.com/repos/dasmatus/losos/releases?per_page=30\n\
             https://github.com/dasmatus/losos/releases/download/v9.9.9/{name}.sha256\n\
             https://github.com/dasmatus/losos/releases/download/v9.9.9/{name}\n"
        )
    );
    let has_secret_tool = Command::new("sh")
        .args(["-c", "command -v secret-tool"])
        .env("PATH", real_path())
        .output()
        .unwrap()
        .status
        .success();
    if has_secret_tool {
        assert!(!out.contains("secret-tool is not installed"), "{out}");
        return;
    }
    for word in [
        "secret-tool is not installed",
        "libsecret-tools",
        "dnf install libsecret",
        "pacman -S libsecret",
    ] {
        assert!(out.contains(word), "{word}: {out}");
    }
}

#[test]
fn names_the_ai_tools_it_finds_and_changes_none() {
    let fake = Fake::new();
    let hint = "AI tools found on this computer: Codex, Zed. To let them read your LosOS files, run: losos agents install";
    let r = fake.run(&[("FAKE_HINT", hint)]);
    assert!(r.status.success(), "{}", text(&r.stderr));
    let out = text(&r.stdout);
    assert!(out.contains(hint), "{out}");
    assert!(out.contains("/manual/ai-agents/"), "{out}");
}

#[test]
fn refuses_another_architecture_or_system_with_a_sentence() {
    let fake = Fake::new();
    let arm = fake.run(&[("FAKE_ARCH", "aarch64")]);
    assert_eq!(arm.status.code(), Some(1));
    assert!(text(&arm.stderr).contains("built for x86_64 only, and this computer is aarch64"));
    let mac = fake.run(&[("FAKE_OS", "Darwin")]);
    assert_eq!(mac.status.code(), Some(1));
    assert!(text(&mac.stderr).contains("Linux only"));
}

#[test]
fn stops_on_a_checksum_that_does_not_match() {
    let fake = Fake::new();
    fs::write(
        fake.served().join(Fake::name()),
        format!("{PROGRAM}# tampered\n"),
    )
    .unwrap();
    let r = fake.run(&[]);
    assert_eq!(r.status.code(), Some(1));
    assert!(text(&r.stderr).contains("does not match its checksum"));
    assert!(!fake.dir.path().join("home/.local/bin/losos").exists());
}

#[test]
fn takes_the_release_from_losos_tag() {
    let fake = Fake::new();
    let missing = fake.run(&[("LOSOS_TAG", "v9.0.0")]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(text(&missing.stderr).contains("download/v9.0.0/losos-linux-x86_64-v9.0.0.sha256"));
    let odd = fake.run(&[("LOSOS_TAG", "../../x")]);
    assert_eq!(odd.status.code(), Some(1));
    assert!(text(&odd.stderr).contains("not a release tag"));
}

#[test]
fn installs_from_beside_itself_out_of_a_build() {
    let fake = Fake::new();
    let build = fake.dir.path().join("build");
    fs::create_dir_all(&build).unwrap();
    fs::write(build.join("losos"), PROGRAM).unwrap();
    let sum = hex::encode(Sha256::digest(PROGRAM));
    fs::write(build.join("SHA256SUMS"), format!("{sum}  losos\n")).unwrap();
    let script = build.join("install.mjs");
    fs::copy(&fake.install_mjs, &script).unwrap();
    let r = fake.run_script(&script, &[]);
    assert!(r.status.success(), "{}", text(&r.stderr));
    let installed = fake.dir.path().join("home/.local/bin/losos");
    assert_eq!(fs::read_to_string(installed).unwrap(), PROGRAM);
    assert!(
        build.join("losos").exists(),
        "the build's folder stays whole"
    );
    assert!(
        !fake.served().join("requests").exists(),
        "nothing was downloaded"
    );
}
