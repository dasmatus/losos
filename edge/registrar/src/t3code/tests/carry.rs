use std::time::Duration;

use tokio::io::{duplex, AsyncReadExt as _, AsyncWriteExt as _};
use tokio::time::{sleep, Instant};

use crate::t3code::carry::{Carry, Quiet};

/// The shim is gone, but what it sent last is still waiting for a box that
/// stopped reading. Nothing would ever wake the copying up.
#[tokio::test(start_paused = true)]
async fn a_box_that_stops_reading_does_not_keep_a_dead_shims_place() {
    let (mut shim, door_side) = duplex(1024);
    let (_worker, other_side) = duplex(16);
    let carried = tokio::spawn(Carry::run(door_side, other_side));
    shim.write_all(&[1; 1000]).await.expect("sent");
    drop(shim);
    let start = Instant::now();
    carried.await.expect("the session ends");
    let quiet = Duration::from_secs(Quiet::Seconds as u64);
    assert!(start.elapsed() >= quiet, "{:?}", start.elapsed());
    assert!(start.elapsed() < quiet * 2, "{:?}", start.elapsed());
}

#[tokio::test(start_paused = true)]
async fn a_session_that_says_a_word_now_and_then_goes_on() {
    let (mut shim, door_side) = duplex(1024);
    let (mut worker, other_side) = duplex(1024);
    let carried = tokio::spawn(Carry::run(door_side, other_side));
    for _ in 0..20 {
        sleep(Duration::from_secs(Quiet::Seconds as u64 - 1)).await;
        worker.write_all(b"beat").await.expect("sent");
        let mut heard = [0; 4];
        shim.read_exact(&mut heard).await.expect("carried");
        assert_eq!(&heard, b"beat");
    }
    drop(worker);
    carried.await.expect("the session ends");
}
