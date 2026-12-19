//! The install watcher's state and its live HTTP/SSE surface.

use losos_ctl::install_screen::Step;
use losos_ctl::install_watch::server::ServerHandle;
use losos_ctl::install_watch::state::{Ansi, InstallStatus, StepStatus, WatchState};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

struct Steps;

impl Steps {
    fn plan() -> [Step; 2] {
        [
            Step {
                todo: "Download",
                doing: "Downloading",
            },
            Step {
                todo: "Install",
                doing: "Installing",
            },
        ]
    }
}

fn fixture() -> Arc<WatchState> {
    let state = Arc::new(WatchState::new(
        "box".to_owned(),
        vec!["http://box.local".to_owned()],
    ));
    state.set_plan(&Steps::plan(), vec!["/dev/sda".to_owned()], true);
    state
}

#[test]
fn strip_ansi_removes_csi_and_osc() {
    assert_eq!(Ansi::strip_ansi("\x1b[31mred\x1b[0m\r"), "red");
    assert_eq!(Ansi::strip_ansi("\x1b]0;title\x07text"), "text");
}

#[test]
fn logs_are_monotonic_and_capped() {
    let state = fixture();
    for i in 0..600 {
        state.push_log(&format!("line {i}"));
    }
    let logs = state.snapshot().logs;
    assert_eq!(logs.len(), 500);
    assert_eq!(logs.first().map(|entry| entry.seq), Some(101));
    assert_eq!(logs.last().map(|entry| entry.seq), Some(600));
    assert!(logs.windows(2).all(|pair| pair[0].seq + 1 == pair[1].seq));
}

#[test]
fn empty_and_ansi_only_lines_are_dropped() {
    let state = fixture();
    state.push_log("   ");
    state.push_log("\x1b[0m\r");
    state.push_log("kept");
    let logs = state.snapshot().logs;
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].seq, 1);
    assert_eq!(logs[0].line, "kept");
}

#[test]
fn progress_counts_done_and_active_steps() {
    let state = fixture();
    assert_eq!(state.snapshot().progress_percent, 25);
    state.update_progress(1, Some("Now".to_owned()), None);
    let snapshot = state.snapshot();
    assert_eq!(snapshot.progress_percent, 75);
    assert_eq!(snapshot.current_step, 1);
}

#[test]
fn succeeded_and_failed_are_terminal() {
    let state = fixture();
    state.mark_succeeded(true);
    let snapshot = state.snapshot();
    assert_eq!(snapshot.status, InstallStatus::Succeeded);
    assert_eq!(snapshot.progress_percent, 100);
    assert!(snapshot.rebooting);
    assert!(snapshot
        .steps
        .iter()
        .all(|step| step.status == StepStatus::Done));

    let failed = fixture();
    failed.mark_failed("boom".to_owned());
    let snapshot = failed.snapshot();
    assert_eq!(snapshot.status, InstallStatus::Failed);
    assert_eq!(snapshot.error.as_deref(), Some("boom"));
}

fn http_get(addr: SocketAddr, path: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: box\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut out = Vec::new();
    let _ = stream.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

fn read_until(stream: &mut TcpStream, got: &mut String, needle: &str) {
    let mut buf = [0_u8; 4096];
    while !got.contains(needle) {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => got.push_str(&String::from_utf8_lossy(&buf[..n])),
            Err(_) => break,
        }
    }
}

#[test]
fn status_is_json_and_not_cached() {
    let state = fixture();
    let handle = ServerHandle::start_server("127.0.0.1:0".parse().unwrap(), state, None).unwrap();
    let response = http_get(handle.addr(), "/api/install/status");
    let lower = response.to_ascii_lowercase();
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(lower.contains("cache-control: no-store"));
    assert!(response.contains("\"hostName\":\"box\""));
    assert!(response.contains("\"status\":\"running\""));
}

#[test]
fn events_replay_snapshot_then_stream_updates() {
    let state = fixture();
    let handle =
        ServerHandle::start_server("127.0.0.1:0".parse().unwrap(), Arc::clone(&state), None)
            .unwrap();
    let mut stream = TcpStream::connect(handle.addr()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(
        stream,
        "GET /api/install/events HTTP/1.1\r\nHost: box\r\n\r\n"
    )
    .unwrap();
    let mut got = String::new();
    read_until(&mut stream, &mut got, "event: snapshot");
    assert!(got.contains("\"hostName\":\"box\""));
    std::thread::sleep(Duration::from_millis(100));
    state.push_log("\x1b[32mhello\x1b[0m");
    state.mark_succeeded(false);
    read_until(&mut stream, &mut got, "event: log");
    read_until(&mut stream, &mut got, "event: status");
    assert!(got.contains("hello"));
    assert!(got.contains("\"status\":\"succeeded\""));
}

#[test]
fn static_files_are_served_but_traversal_is_not() {
    let dir = assert_fs::TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("install")).unwrap();
    std::fs::write(dir.path().join("install/index.html"), "<h1>hi</h1>").unwrap();
    std::fs::write(dir.path().join("app.js"), "console.log(1)").unwrap();
    let state = fixture();
    let handle = ServerHandle::start_server(
        "127.0.0.1:0".parse().unwrap(),
        state,
        Some(dir.path().to_path_buf()),
    )
    .unwrap();

    let root = http_get(handle.addr(), "/");
    assert!(root.contains("<h1>hi</h1>"));
    let js = http_get(handle.addr(), "/app.js");
    assert!(js.contains("console.log(1)"));
    assert!(js
        .to_ascii_lowercase()
        .contains("content-type: text/javascript"));
    let bad = http_get(handle.addr(), "/../app.js");
    assert!(bad.starts_with("HTTP/1.1 404"));
    let encoded = http_get(handle.addr(), "/%2e%2e/app.js");
    assert!(encoded.starts_with("HTTP/1.1 404"));
}
