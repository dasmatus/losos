use super::fake;

#[test]
fn a_daemon_that_leaves_is_not_restarted() {
    let (_dir, daemon, rx) = fake(vec![(200, "")]);
    daemon.leave_or(|_| panic!("restarted")).unwrap();
    assert_eq!(rx.recv().unwrap().0, "POST /swarm/leave?force=1 HTTP/1.0");
}

#[test]
fn a_daemon_that_hangs_is_restarted_and_the_leave_still_fails() {
    let (_dir, daemon, _rx) = fake(vec![
        (500, r#"{"message":"context deadline exceeded"}"#),
        (200, r#"{"Version":"29.8.0"}"#),
    ]);
    let mut restarts = 0;
    let left = daemon.leave_or(|_| {
        restarts += 1;
        Ok(())
    });
    assert_eq!(restarts, 1);
    let said = format!("{:#}", left.unwrap_err());
    assert!(said.contains("was restarted"), "{said}");
    assert!(said.contains("context deadline exceeded"), "{said}");
}

#[test]
fn a_daemon_that_is_not_running_is_left_to_systemd() {
    let (dir, daemon, _rx) = fake(vec![]);
    std::fs::remove_file(dir.path().join("docker.sock")).unwrap();
    assert!(daemon.leave_or(|_| panic!("restarted")).is_err());
}
