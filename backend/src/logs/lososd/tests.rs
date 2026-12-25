use super::*;
use std::net::TcpListener;

#[test]
fn nobody_listening_is_down() {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    // The listener is gone by now.
    assert_eq!(Lososd::new(port).get("/api/me", &[]), Answer::Down);
}

#[test]
fn headers_go_along_without_line_breaks() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let n = s.read(&mut buf).unwrap();
        s.write_all(b"HTTP/1.0 200 OK\r\n\r\n{\"name\":\"matus\"}")
            .unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    });
    let answer = Lososd::new(addr).get(
        "/api/me",
        &[("Remote-User", "matus\r\nX-Losos-As: root".to_string())],
    );
    assert_eq!(answer, Answer::Json(serde_json::json!({"name": "matus"})));
    let request = server.join().unwrap();
    assert!(
        request.contains("Remote-User: matusX-Losos-As: root\r\n"),
        "{request}"
    );
    assert!(!request.contains("\nX-Losos-As"));
}
