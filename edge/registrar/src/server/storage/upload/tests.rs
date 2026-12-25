use axum::body::{Body, Bytes};
use futures_util::{stream, StreamExt as _};

use super::{Cut, Upload};

/// A body of `count` pieces that then ends, or says nothing more.
fn body(count: usize, ends: bool) -> Body {
    let pieces = stream::iter(0..count).map(|_| Ok::<_, std::io::Error>(Bytes::from("pack")));
    if ends {
        Body::from_stream(pieces)
    } else {
        Body::from_stream(pieces.chain(stream::pending()))
    }
}

#[tokio::test]
async fn a_body_is_read_up_to_its_limit() {
    let read = Upload::read(body(2, true), 8).await;
    assert_eq!(read, Ok(b"packpack".to_vec()));
    assert_eq!(Upload::read(body(3, true), 8).await, Err(Cut::TooLarge));
}

#[tokio::test(start_paused = true)]
async fn a_body_that_stalls_gives_its_place_up() {
    let began = tokio::time::Instant::now();
    assert_eq!(Upload::read(body(1, false), 8).await, Err(Cut::TooSlow));
    assert_eq!(began.elapsed().as_secs(), 30);
}
