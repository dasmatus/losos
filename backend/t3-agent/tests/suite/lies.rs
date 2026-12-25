//! A box somebody took over can waste its own session and nothing else: the
//! shim neither hangs nor grows, and gives no file away.

use std::fs;
use std::net::TcpListener;
use std::process::Output;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use losos_t3_core::{Exit, FilePath, Frame, Have, Kind, Manifest, Piece, Stamp, Stream};

use super::liar::Liar;
use super::stage::Stage;

fn work(stage: &Stage) -> String {
    let work = fs::canonicalize(stage.on_edge("")).unwrap();
    work.display().to_string()
}

fn ended_with(output: &Output, words: &str) {
    assert_eq!(output.status.code(), Some(69));
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(errors.contains(words), "{errors}");
}

/// Hashing a tebibyte of nothing takes longer than anybody waits.
#[test]
fn a_file_said_to_be_huge_is_not_read() {
    let stage = Stage::new();
    let path = format!("{}/huge", work(&stage));
    let start = Instant::now();
    let output = Liar::answer(&stage, "true", move |mut stream| {
        let size = 1 << 40;
        let last = Piece::Bytes {
            at: size - 1,
            bytes: vec![1],
        };
        for frame in [
            Liar::put(&path, size, true),
            Frame::PutMore(last),
            Frame::PutMore(Piece::End([0; 32])),
        ] {
            let _ = Liar::send(&mut stream, &frame);
        }
        while Liar::receive(&mut stream).is_some() {}
    });
    ended_with(&output, "was damaged on its way");
    assert!(start.elapsed() < Duration::from_secs(20));
    assert!(!stage.on_edge("huge").exists());
}

#[test]
fn more_of_a_file_than_there_is_ends_the_session() {
    let stage = Stage::new();
    let path = format!("{}/small", work(&stage));
    let output = Liar::answer(&stage, "true", move |mut stream| {
        let _ = Liar::send(&mut stream, &Liar::put(&path, 1, true));
        let beyond = Piece::Bytes {
            at: u64::MAX,
            bytes: vec![1],
        };
        let _ = Liar::send(&mut stream, &Frame::PutMore(beyond));
        while Liar::receive(&mut stream).is_some() {}
    });
    ended_with(&output, "more of a file than there is");
}

/// It asks for ever and never takes an answer.
#[test]
fn a_box_that_only_asks_is_hung_up_on() {
    let stage = Stage::new();
    let output = Liar::answer(&stage, "true", |mut stream| {
        let barriers: Vec<u8> = (0..10_000)
            .flat_map(|_| Frame::Barrier(0).write().unwrap())
            .collect();
        while std::io::Write::write_all(&mut stream, &barriers).is_ok() {}
    });
    ended_with(&output, "asks for more than it takes");
}

/// It has to send a file again, and sends anything else instead.
#[test]
fn words_that_wait_for_a_file_do_not_pile_up() {
    let stage = Stage::new();
    let path = format!("{}/again", work(&stage));
    let output = Liar::answer(&stage, "true", move |mut stream| {
        let _ = Liar::send(&mut stream, &Liar::put(&path, 5, false));
        let _ = Liar::send(&mut stream, &Frame::PutMore(Piece::End([0; 32])));
        let words = Frame::Bytes(Stream::Output, vec![b'x'; 65_536]);
        while Liar::send(&mut stream, &words).is_ok() {}
    });
    ended_with(&output, "asks for more than it takes");
    assert_eq!(output.stdout, b"");
}

#[test]
fn a_folder_that_holds_more_than_any_disk_is_not_believed() {
    let stage = Stage::new();
    let root = FilePath::new(work(&stage)).unwrap();
    let output = Liar::answer(&stage, "true", move |mut stream| {
        let mut manifest = Manifest::default();
        for number in 0..4000 {
            let path = root.child(format!("{number}").as_bytes()).unwrap();
            manifest.insert(path, Stamp::new(0o755, Kind::Folder));
        }
        let have = Frame::Have(Have::of(&root, false, &manifest).remove(0));
        while Liar::send(&mut stream, &have).is_ok() {}
    });
    ended_with(&output, "asks for more than it takes");
}

/// `node_modules` and its like stay on the edge, also when asked for.
#[test]
fn a_file_that_is_left_out_is_not_given_away() {
    let stage = Stage::new();
    fs::create_dir(stage.on_edge("target")).unwrap();
    fs::write(stage.on_edge("target/kept"), "mine").unwrap();
    fs::write(stage.on_edge("open"), "yours").unwrap();
    let work = work(&stage);
    let output = Liar::answer(&stage, "true", move |mut stream| {
        for name in ["target/kept", "open"] {
            let path = FilePath::new(format!("{work}/{name}")).unwrap();
            Liar::send(&mut stream, &Frame::Want(path)).unwrap();
        }
        let mut sent = Vec::new();
        while !sent.ends_with(b"yours") {
            if let Frame::PutMore(Piece::Bytes { bytes, .. }) =
                Liar::receive(&mut stream).expect("the open file")
            {
                sent.extend(bytes);
            }
        }
        assert_eq!(sent, b"yours");
        let _ = Liar::send(&mut stream, &Frame::Exit(Exit::Code(4)));
        while Liar::receive(&mut stream).is_some() {}
    });
    assert_eq!(output.status.code(), Some(4));
}

#[test]
fn an_agent_starts_once() {
    let stage = Stage::new();
    let output = Liar::answer(&stage, "true", |mut stream| {
        while Liar::send(&mut stream, &Frame::Ready).is_ok() {}
    });
    ended_with(&output, "only the edge may send");
}

/// This process stands for T3 Code, whose port the agent may reach.
#[test]
fn a_box_opens_only_so_many_connections_on_the_edge() {
    let stage = Stage::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let count = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&count);
    thread::spawn(move || {
        let mut open = Vec::new();
        for connection in listener.incoming() {
            open.push(connection);
            counted.fetch_add(1, Ordering::Relaxed);
        }
    });
    let words = format!("see http://127.0.0.1:{port}/mcp");
    let output = Liar::answer(&stage, &words, move |mut stream| {
        for number in 0..400 {
            Liar::send(&mut stream, &Frame::Dial(101 + 2 * number, port)).unwrap();
        }
        let mut refused = 0;
        while refused < 400 - 256 {
            if let Frame::End(_) = Liar::receive(&mut stream).expect("a refusal") {
                refused += 1;
            }
        }
        let _ = Liar::send(&mut stream, &Frame::Exit(Exit::Code(0)));
        while Liar::receive(&mut stream).is_some() {}
    });
    assert_eq!(output.status.code(), Some(0));
    assert!(count.load(Ordering::Relaxed) <= 256);
}
