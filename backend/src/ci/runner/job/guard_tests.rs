//! What a job may not do to its runner: write outside its folder, pass
//! with a step that never ran, or bring a masked secret into the log.

use super::tests::{go, payload, temp};
use super::*;

/// A job plants links where the runner writes its Nix script; the file
/// they point at stays as it was.
#[test]
fn a_nix_build_writes_through_no_planted_link() {
    let mine = temp();
    std::fs::create_dir_all(&mine).unwrap();
    let target = mine.join("mail");
    std::fs::write(&target, "secret").unwrap();
    let p = payload("[{uses: losos/nix-build}]", &json!({}));
    let (out, _) = go(&p, |dirs| {
        for count in 1..9 {
            let link = dirs.temp().join(format!("_nix_{count}.sh"));
            std::os::unix::fs::symlink(&target, link).unwrap();
        }
    });
    assert_eq!(*out.state(), State::Failure);
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "secret");
    let _ = std::fs::remove_dir_all(mine);
}

#[test]
fn a_step_with_a_bad_env_fails_the_job() {
    let steps = "[{run: 'true', env: {X: '${{ nope( }}'}}]";
    let (out, _) = go(&payload(steps, &json!({})), |_| {});
    assert_eq!(*out.state(), State::Failure);
}

#[test]
fn a_bad_line_in_a_command_file_is_masked() {
    let steps = r#"
- run: echo "::add-mask::s3cret"
- run: echo s3cret >> "$GITHUB_ENV"
"#;
    let (_, log) = go(&payload(steps, &json!({})), |_| {});
    let told = log.lines().find(|line| line.contains("##[error]")).unwrap();
    assert!(told.contains("***") && !told.contains("s3cret"), "{told}");
}
