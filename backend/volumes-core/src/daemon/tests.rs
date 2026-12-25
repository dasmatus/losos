use super::Daemon;

#[test]
fn a_daemon_knows_the_driver_once_it_lists_it() {
    let read = |body: &str| Daemon::body(&alloc::format!("HTTP/1.0 200 OK\r\n\r\n{body}"));
    let new = read(r#"{"Plugins":{"Volume":["local"]}}"#).expect("JSON");
    assert!(!Daemon::knows_driver(&new));
    let told = read(r#"{"Plugins":{"Volume":["local","losos"]}}"#).expect("JSON");
    assert!(Daemon::knows_driver(&told));
    assert!(Daemon::body("HTTP/1.0 200 OK").is_err());
}
