//! The stand-in for LosOS Login that the companion's tests ask.

use super::*;

/// A stand-in LosOS Login: answers each introspection from the table and
/// keeps the questions.
pub(super) fn login() -> (String, Arc<Mutex<Vec<String>>>) {
    let marker = HeldPort::new();
    let listener = TcpListener::bind(("127.0.0.1", marker.number())).unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        let _marker = marker;
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                head.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let body = String::from_utf8(body).unwrap();
            seen.lock().unwrap().push(format!("{head}{body}"));
            let exp = chrono_now() + 3600;
            let answer = if body.contains(&format!("token={ADA}&")) {
                json!({ "active": true, "client_id": "losos-companion", "exp": exp, "username": "ada" })
            } else if body.contains(&format!("token={BACKUPS}&")) {
                json!({ "active": true, "client_id": "losos-backups", "exp": exp, "username": "ada" })
            } else if body.contains(&format!("token={OTHER_CLIENT}&")) {
                json!({ "active": true, "client_id": "gitlab", "exp": exp, "username": "ada" })
            } else {
                json!({ "active": false })
            }
            .to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{answer}",
                answer.len()
            );
        }
    });
    (addr, asked)
}

fn chrono_now() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap()
}
