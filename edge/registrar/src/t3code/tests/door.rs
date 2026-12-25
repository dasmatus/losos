use std::os::unix::fs::PermissionsExt as _;
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use super::edge::{Edge, Worker};
use crate::t3code::door::Limit;

/// Until the door has seen that a session is over.
async fn until_free(edge: &Edge, id: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while edge.sessions(id) > 0 {
        assert!(Instant::now() < deadline, "the session on {id} never ended");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn a_session_reaches_the_calmest_box_and_bytes_pass_both_ways() {
    let edge = Edge::start(&[("busy", Worker::Echo), ("calm", Worker::Echo)]).await;
    edge.code().note("busy", Some(90));
    edge.code().note("calm", Some(10));
    // The shim need not wait for the answer before it sends.
    let (mut shim, answer) = edge.ask("{\"key\":\"site codex\"}\nfirst ").await;
    assert_eq!(answer, r#"{"box":"calm"}"#);
    shim.write_all(b"second").await.expect("sent");
    let mut heard = [0; 12];
    shim.read_exact(&mut heard).await.expect("an echo");
    assert_eq!(&heard, b"first second");
    assert_eq!((edge.sessions("calm"), edge.sessions("busy")), (1, 0));
    drop(shim);
    until_free(&edge, "calm").await;
}

#[tokio::test]
async fn boxes_that_are_gone_silent_or_strangers_are_passed_over() {
    let edge = Edge::start(&[
        ("gone", Worker::Gone),
        ("silent", Worker::Silent),
        ("stranger", Worker::Stranger),
        ("good", Worker::Echo),
    ])
    .await;
    for (id, load) in [("gone", 1), ("silent", 2), ("stranger", 3), ("good", 400)] {
        edge.code().note(id, Some(load));
    }
    let start = Instant::now();
    let (_shim, answer) = edge.ask("{\"key\":\"k\"}\n").await;
    assert_eq!(answer, r#"{"box":"good"}"#);
    let waited = start.elapsed();
    let limit = Duration::from_secs(Limit::DialSeconds as u64);
    assert!(waited >= limit && waited < limit * 2, "{waited:?}");
    assert_eq!(edge.sessions("silent"), 0);
}

#[tokio::test]
async fn a_worker_with_the_wrong_secret_gets_no_session() {
    let edge = Edge::start(&[("den", Worker::Stranger)]).await;
    let (mut shim, answer) = edge.ask("{\"key\":\"k\"}\nprivate").await;
    assert!(answer.contains("No box answered"), "{answer}");
    let mut rest = Vec::new();
    // The kernel may say that what was sent was never read.
    let _ = shim.read_to_end(&mut rest).await;
    assert_eq!(rest, [] as [u8; 0]);
    assert_eq!(edge.sessions("den"), 0);
}

#[tokio::test]
async fn with_no_box_connected_the_shim_hears_why() {
    let edge = Edge::start(&[("den", Worker::Echo)]).await;
    edge.code().assign(&mut []);
    let (_shim, answer) = edge.ask("{\"key\":\"k\"}\n").await;
    assert!(answer.contains("is connected to this edge"), "{answer}");
}

#[tokio::test]
async fn a_line_that_is_no_request_is_refused() {
    let edge = Edge::start(&[("den", Worker::Echo)]).await;
    let (_shim, answer) = edge.ask("codex\n").await;
    assert!(answer.contains("did not understand"), "{answer}");
    let (_shim, answer) = edge.ask(&"x".repeat(16_384)).await;
    assert!(answer.contains("did not understand"), "{answer}");
}

#[tokio::test]
async fn a_full_door_says_so_and_opens_again() {
    let edge = Edge::start(&[("den", Worker::Echo)]).await;
    let mut waiting = Vec::new();
    for _ in 0..Limit::Connections as u32 {
        waiting.push(edge.connect().await);
    }
    let (_shim, answer) = edge.ask("").await;
    assert!(answer.contains("Too many agents"), "{answer}");
    drop(waiting);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let (_shim, answer) = edge.ask("{\"key\":\"k\"}\n").await;
        if answer == r#"{"box":"den"}"# {
            break;
        }
        assert!(Instant::now() < deadline, "{answer}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn the_socket_is_for_its_group_and_takes_an_old_ones_place() {
    let edge = Edge::start(&[("den", Worker::Echo)]).await;
    let socket = edge.code().opts.socket().to_path_buf();
    let mode = std::fs::metadata(&socket).expect("a socket").permissions();
    assert_eq!(mode.mode() & 0o777, 0o660);
    let again = crate::t3code::T3Code::open(&edge.code().opts);
    assert!(again.is_ok(), "a leftover socket stops the edge");
}
