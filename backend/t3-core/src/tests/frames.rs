use std::prelude::v1::*;

use super::Some as Test;
use crate::{
    Agent, Broken, Exit, Frame, Gone, Have, Head, Limit, Manifest, Piece, Put, Root, Sort, Start,
    Stream,
};

struct Wire;

impl Wire {
    fn back(frame: &Frame) -> Frame {
        let bytes = frame.write().expect("it fits");
        let head = Head::read(bytes[..5].try_into().expect("five bytes")).expect("a head");
        assert_eq!(head.length(), bytes.len() - 5);
        head.frame(&bytes[5..]).expect("it reads")
    }
}

#[test]
fn every_frame_reads_back() {
    let path = Test::path("/home/coder/a/b");
    let start = Start::new(Agent::Codex, Vec::from(["app-server".into()]), "/".into())
        .environment([("TERM".into(), "x".into()), ("PATH".into(), "/bin".into())])
        .ports([3773]);
    let mut manifest = Manifest::default();
    manifest.insert(path.clone(), Test::link("../c"));
    let root = Root::new(path.clone(), Sort::Project).keeping(["dist/target".into()]);
    let mut frames = Vec::from([
        Frame::Start(start),
        Frame::Ready,
        Frame::Signal(15),
        Frame::Exit(Exit::Code(3)),
        Frame::Exit(Exit::Signal(9)),
        Frame::Put(Put::new(path.clone(), None, Test::folder(), true)),
        Frame::Put(Put::new(
            path.clone(),
            Some(Test::file(1, -5)),
            Test::file(u64::MAX, i64::MAX),
            false,
        )),
        Frame::PutMore(Piece::Bytes {
            at: 65_536,
            bytes: Vec::from([0, 255]),
        }),
        Frame::PutMore(Piece::End([7; 32])),
        Frame::Gone(Gone::new(path.clone(), Some(Test::link("x")))),
        Frame::Barrier(1),
        Frame::BarrierDone(2),
        Frame::Listen(3773),
        Frame::Dial(17, 4096),
        Frame::Failed("no".into()),
        Frame::Root(root, [3; 32]),
        Frame::Want(path.clone()),
    ]);
    frames.extend(
        Have::of(&path, true, &manifest)
            .into_iter()
            .map(Frame::Have),
    );
    for stream in [
        Stream::Input,
        Stream::Output,
        Stream::Errors,
        Stream::Port(16),
    ] {
        frames.push(Frame::Bytes(stream, Vec::from(*b"hi")));
        frames.push(Frame::End(stream));
    }
    for frame in frames {
        assert_eq!(Wire::back(&frame), frame);
    }
}

#[test]
fn what_is_too_long_or_unknown_is_refused() {
    let long = Frame::Bytes(Stream::Input, std::vec![0; Limit::Frame.bytes() + 1]);
    assert_eq!(long.write(), Err(Broken::TooLong));
    assert_eq!(Head::read([0, 16, 0, 1, 3]), Err(Broken::TooLong));
    let head = |kind, length| Head::read([0, 0, 0, length, kind]).expect("a head");
    assert_eq!(head(99, 0).frame(&[]), Err(Broken::UnknownKind(99)));
    // A barrier of three bytes, and one of five.
    assert_eq!(head(12, 3).frame(&[0; 3]), Err(Broken::Unreadable));
    assert_eq!(head(12, 5).frame(&[0; 5]), Err(Broken::Unreadable));
}

#[test]
fn a_path_that_climbs_does_not_even_read() {
    let mut bytes = Frame::Gone(Gone::new(Test::path("/home/coder/a/bb/c"), None))
        .write()
        .expect("it fits");
    let at = bytes
        .windows(2)
        .position(|pair| pair == b"bb")
        .expect("it is there");
    bytes[at..at + 2].copy_from_slice(b"..");
    let head = Head::read(bytes[..5].try_into().expect("five")).expect("a head");
    assert!(matches!(head.frame(&bytes[5..]), Err(Broken::Outside(_))));
}

#[test]
fn a_long_manifest_goes_in_frames_that_fit() {
    let mut manifest = Manifest::default();
    for number in 0..20_000 {
        let path = std::format!("/home/coder/project/some/folder/file-{number}");
        manifest.insert(Test::path(&path), Test::file(number, 1));
    }
    let frames = Have::of(&Test::path("/home/coder/project"), false, &manifest);
    assert!(frames.len() > 1);
    let mut joined = Manifest::default();
    for have in frames {
        let Frame::Have(have) = Wire::back(&Frame::Have(have)) else {
            std::panic!("another frame");
        };
        joined.extend(have.entries());
    }
    assert_eq!(joined, manifest);
}
