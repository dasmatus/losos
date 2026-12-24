//! Tests of `sandbox`.

use super::*;

#[test]
fn the_host_streams_and_times_out() {
    let mut lines = Vec::new();
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "echo one; echo two >&2; exit 3"]);
    let exit = stream(cmd, Duration::from_secs(10), &|| false, &mut |l| {
        lines.push(l.to_string());
    })
    .unwrap();
    assert_eq!(exit, Exit::Code(3));
    lines.sort();
    assert_eq!(lines, vec!["one", "two"]);
    let mut cmd = Command::new("sleep");
    cmd.arg("10");
    let exit = stream(cmd, Duration::from_millis(300), &|| false, &mut |_| {}).unwrap();
    assert_eq!(exit, Exit::TimedOut);
}
