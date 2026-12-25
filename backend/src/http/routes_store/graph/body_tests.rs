//! What a caller hears who is still sending when they are refused.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::json;

use super::test_box::TestBox;

/// Sends `size` bytes the way nginx on a busy box does: with a pause, and
/// all of them before it reads. The status, or what went wrong on the way.
fn sent(port: u16, key: &str, size: usize) -> std::io::Result<String> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    let head = format!(
        "POST /api/graphql HTTP/1.0\r\nHost: box\r\nAuthorization: Bearer {key}\r\n\
         Content-Type: application/json\r\nContent-Length: {size}\r\n\r\n"
    );
    stream.write_all(head.as_bytes())?;
    let chunk = vec![b' '; 1 << 16];
    let chunks = size / chunk.len();
    for number in 0..chunks {
        if number == chunks / 2 {
            std::thread::sleep(Duration::from_secs(6));
        }
        stream.write_all(&chunk)?;
    }
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    Ok(answer.split(' ').nth(1).unwrap_or_default().to_string())
}

#[actix_web::test]
async fn a_refused_caller_can_send_all_of_a_large_body_and_hears_why() {
    let here = TestBox::start(
        "body",
        &json!({ "mode": "local", "sharing": false }),
        |_| {},
    );
    let port = here.port();
    let ask = |key: String| actix_web::web::block(move || sent(port, &key, 30 << 20).unwrap());
    let known = ask("0".repeat(64));
    let stranger = ask("1".repeat(64));
    assert_eq!(known.await.unwrap(), "413");
    assert_eq!(stranger.await.unwrap(), "401");
}
