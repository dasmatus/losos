use super::{Outside, Programs};
use losos_forge_core::outside::{Answer, Ask};
use std::os::unix::net::UnixListener;
use std::path::Path;

fn picture() -> Ask {
    Ask::Picture {
        url: "https://example.org/a.png".into(),
    }
}

/// A curl that answers with the address it was given.
fn echo(dir: &Path) -> String {
    let path = dir.join("curl");
    let script = "#!/bin/sh\nfor last; do :; done\nprintf '%s\\n<<losos-outside>>200' \"$last\"\n";
    std::fs::write(&path, script).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&path, mode).unwrap();
    path.display().to_string()
}

#[test]
fn a_question_goes_over_the_socket_and_back() {
    let tmp = tempfile::tempdir().unwrap();
    let (curl, socket) = (echo(tmp.path()), tmp.path().join("s"));
    let listener = UnixListener::bind(&socket).unwrap();
    let fetcher = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let programs = Programs::new(curl, "git".into());
        programs.serve_one(&stream, &stream).unwrap();
    });
    let answer = Outside::Socket(socket).ask(&picture());
    fetcher.join().unwrap();
    assert_eq!(
        answer,
        Answer::of(200, b"https://example.org/a.png".to_vec())
    );
}

#[test]
fn what_goes_wrong_is_said() {
    let tmp = tempfile::tempdir().unwrap();
    let nobody = Outside::Socket(tmp.path().join("nobody")).ask(&picture());
    assert!(nobody.error().contains("did not answer"));
    let missing =
        Outside::Programs(Programs::new("/nowhere/curl".into(), "git".into())).ask(&picture());
    assert!(missing.error().contains("could not run curl"));

    let mut out = Vec::new();
    let programs = Programs::new("curl".into(), "git".into());
    programs.serve_one(&b"rm -rf /\n"[..], &mut out).unwrap();
    let answer = Answer::read(&out).unwrap();
    assert!(answer.error().contains("not understood"));
}
