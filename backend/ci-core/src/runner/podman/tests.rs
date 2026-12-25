use super::Podman;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[test]
fn k8s_file_lines_join_their_parts() {
    let mut got = Vec::new();
    let mut partial = String::new();
    Podman::k8s_lines(
        "2026-10-21T10:00:00Z stdout P hel\n2026-10-21T10:00:00Z stdout F lo\n2026-10-21T10:00:01Z stderr F two words",
        &mut partial,
        &mut |line| got.push(line.to_string()),
    );
    assert_eq!(got, ["hello", "two words"]);
    assert!(Podman::noise(&"a".repeat(64)));
    assert!(!Podman::noise("Pulling postgres:16"));
}

#[test]
fn states_say_how_a_container_ended() {
    assert_eq!(Podman::exit_code("exited 3"), Some(3));
    assert_eq!(Podman::exit_code("exited "), Some(-1));
    assert_eq!(Podman::exit_code("running healthy"), None);
    assert!(Podman::healthy("running healthy"));
    assert!(!Podman::healthy("running starting"));
    assert!(Podman::exited("exited 0") && !Podman::exited("running"));
    assert!(Podman::down("exited 0") && Podman::down("created"));
    assert!(!Podman::down("running healthy") && !Podman::down(""));
    assert_eq!(Podman::last_line("a warning\nrunning"), "running");
    assert_eq!(Podman::last_line(""), "");
}

#[test]
fn a_failure_is_the_last_line_of_the_complaint() {
    assert_eq!(
        Podman::failure("up", "pulling\nno such image\n"),
        "pm container up: no such image"
    );
    assert_eq!(Podman::failure("", " \n"), "pm container : failed");
}
