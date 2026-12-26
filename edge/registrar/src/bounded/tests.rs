use super::{AnswerLimit, BodyFault, BoundedBody};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// One HTTP answer on loopback: `head`, then `piece` over and over for as
/// long as the reader takes it, `times` at most.
async fn answer(head: &'static str, piece: &'static [u8], times: usize) -> reqwest::Response {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0u8; 1024];
        let _ = socket.read(&mut request).await;
        let _ = socket.write_all(head.as_bytes()).await;
        for _ in 0..times {
            if socket.write_all(piece).await.is_err() {
                return;
            }
        }
    });
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(url)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn an_answer_within_the_limit_is_read_whole() {
    let head = "HTTP/1.1 200 OK\r\ncontent-length: 7\r\n\r\n";
    let text = answer(head, b"{\"a\":1}", 1)
        .await
        .text_within(AnswerLimit::Pin)
        .await;
    assert_eq!(text.unwrap(), "{\"a\":1}");
    let value: serde_json::Value = answer(head, b"{\"a\":1}", 1)
        .await
        .json_within(AnswerLimit::Pin)
        .await
        .unwrap();
    assert_eq!(value["a"], 1);
}

#[tokio::test]
async fn a_declared_length_over_the_limit_is_refused_before_the_body() {
    // The body never comes: waiting for it would hang.
    let head = "HTTP/1.1 200 OK\r\ncontent-length: 99999999\r\n\r\n";
    let read = answer(head, b"", 0)
        .await
        .bytes_within(AnswerLimit::Pin)
        .await;
    assert!(matches!(read, Err(BodyFault::TooLarge(1024))));
}

#[tokio::test]
async fn an_endless_answer_is_dropped_at_the_limit() {
    let head = "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n";
    let read = answer(head, b"10\r\n0123456789abcdef\r\n", usize::MAX)
        .await
        .bytes_within(AnswerLimit::Pin)
        .await;
    assert!(matches!(read, Err(BodyFault::TooLarge(1024))));
}

#[tokio::test]
async fn an_answer_cut_short_is_not_taken_for_whole() {
    let head = "HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n";
    let read = answer(head, b"half", 1)
        .await
        .text_within(AnswerLimit::Pin)
        .await;
    assert!(matches!(read, Err(BodyFault::Broken(_))));
}
