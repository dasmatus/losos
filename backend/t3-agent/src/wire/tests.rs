//! What the loop does with an end that stops talking.

use losos_t3_core::{FilePath, Frame, Side, Stream, Wait};
use tokio::io::{duplex, split, AsyncReadExt as _, AsyncWriteExt as _, DuplexStream};
use tokio::time::{sleep, Instant};

use super::{Connection, Engine, Event};
use crate::files::Sync;
use crate::home::Home;

/// One end, over a home folder of its own, and the connection to it.
fn engine(name: &str) -> (Engine, DuplexStream) {
    let name = format!("losos-t3-wire-{name}-{}", std::process::id());
    let home = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&home).unwrap();
    let home = Home::new(FilePath::new(home.display().to_string()).unwrap());
    let sync = Sync::open(Side::Edge, &home).unwrap();
    std::fs::remove_dir_all(home.at()).unwrap();
    let (here, there) = duplex(65_536);
    let (read, write) = split(here);
    (Engine::new(Connection::new(read, write), sync), there)
}

#[tokio::test(start_paused = true)]
async fn an_end_that_stops_in_the_middle_of_a_frame_is_lost() {
    let (mut engine, mut other) = engine("middle");
    let frame = Frame::Bytes(Stream::Output, vec![1; 1000]).write().unwrap();
    other.write_all(&frame[..500]).await.unwrap();
    let start = Instant::now();
    assert!(matches!(engine.next().await.unwrap(), Event::Lost));
    assert!(start.elapsed() > Wait::Lost.long());
    assert!(start.elapsed() < Wait::Lost.long() * 2);
}

/// It neither reads nor speaks, but its connection stays.
#[tokio::test(start_paused = true)]
async fn an_end_that_never_reads_is_lost() {
    let (mut engine, _other) = engine("deaf");
    for _ in 0..100 {
        engine.send(Frame::Bytes(Stream::Output, vec![1; 65_536]));
    }
    assert!(matches!(engine.next().await.unwrap(), Event::Lost));
}

#[tokio::test(start_paused = true)]
async fn a_sign_of_life_now_and_then_is_enough() {
    let (mut engine, mut other) = engine("alive");
    let alive = tokio::spawn(async move {
        for _ in 0..30 {
            sleep(Wait::Lost.long() / 2).await;
            let beat = Frame::Barrier(0).write().unwrap();
            other.write_all(&beat).await.unwrap();
            let mut heard = vec![0; 4096];
            assert!(other.read(&mut heard).await.unwrap() > 0);
        }
    });
    let start = Instant::now();
    assert!(matches!(engine.next().await.unwrap(), Event::Lost));
    assert!(start.elapsed() > Wait::Lost.long() * 14);
    alive.await.unwrap();
}
