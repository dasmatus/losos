//! The environment asks and answers as frames.

use std::prelude::v1::*;

use crate::{Broken, DirEntry, EnvAnswer, EnvAsk, EnvLimit, Frame, Head};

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
fn env_frames_read_back() {
    let ask = EnvAsk::Exec {
        command: "printf hi".into(),
        args: Some(Vec::from(["-c".into(), "true".into()])),
        cwd: Some("/home/coder".into()),
        timeout_secs: Some(5),
    };
    assert_eq!(Frame::EnvAsk(ask.clone()).write().expect("it fits")[4], 22);
    let asks = Vec::from([
        ask,
        EnvAsk::ReadFile {
            path: "/home/coder/a".into(),
            offset: Some(2),
            limit: Some(8),
        },
        EnvAsk::WriteFile {
            path: "/home/coder/a".into(),
            content: "hi".into(),
            create_dirs: Some(true),
        },
        EnvAsk::ListDir {
            path: "/home/coder".into(),
        },
    ]);
    for ask in asks {
        let frame = Frame::EnvAsk(ask);
        assert_eq!(Wire::back(&frame), frame);
    }
    let entry = DirEntry::new("a", "file", 3);
    assert_eq!((entry.name(), entry.kind(), entry.size()), ("a", "file", 3));
    let entries = Vec::from([entry]);
    let answer = EnvAnswer::Exec {
        exit_code: Some(0),
        signal: None,
        stdout: "out".into(),
        stderr: "err".into(),
        timed_out: false,
        truncated: true,
    };
    assert_eq!(
        Frame::EnvAnswer(answer.clone()).write().expect("it fits")[4],
        23
    );
    let answers = Vec::from([
        answer,
        EnvAnswer::Exec {
            exit_code: None,
            signal: Some(9),
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
            truncated: false,
        },
        EnvAnswer::ReadFile {
            content: "hi".into(),
            size: 4,
            offset: 2,
            truncated: true,
        },
        EnvAnswer::WriteFile { bytes: 2 },
        EnvAnswer::ListDir {
            entries,
            truncated: false,
        },
        EnvAnswer::Error {
            message: "no".into(),
        },
    ]);
    for answer in answers {
        let frame = Frame::EnvAnswer(answer);
        assert_eq!(Wire::back(&frame), frame);
    }
}

#[test]
fn invalid_asks_are_refused() {
    let exec = |command: String, args: Option<Vec<String>>, cwd: Option<String>| EnvAsk::Exec {
        command,
        args,
        cwd,
        timeout_secs: None,
    };
    assert_eq!(
        exec(String::new(), None, None).validate(),
        Err(Broken::Unreadable)
    );
    let long = "x".repeat(EnvLimit::Command.value() + 1);
    assert_eq!(exec(long, None, None).validate(), Err(Broken::TooLong));
    let many: Vec<String> = (0..=EnvLimit::Args.value())
        .map(|_| String::from("x"))
        .collect();
    assert_eq!(
        exec("echo".into(), Some(many), None).validate(),
        Err(Broken::TooLong)
    );
    let long_arg = "x".repeat(EnvLimit::Arg.value() + 1);
    assert_eq!(
        exec("echo".into(), Some(Vec::from([long_arg])), None).validate(),
        Err(Broken::TooLong)
    );
    let cwd = exec("echo".into(), None, Some("/a/../b".into()));
    assert!(matches!(cwd.validate(), Err(Broken::Outside(_))));
    let read = EnvAsk::ReadFile {
        path: "a".into(),
        offset: None,
        limit: None,
    };
    assert!(matches!(read.validate(), Err(Broken::Outside(_))));
    let write = EnvAsk::WriteFile {
        path: "/a".into(),
        content: "x".repeat(EnvLimit::Write.value() + 1),
        create_dirs: None,
    };
    assert_eq!(write.validate(), Err(Broken::TooLong));
    let list = EnvAsk::ListDir {
        path: "/a/./b".into(),
    };
    assert!(matches!(list.validate(), Err(Broken::Outside(_))));
}

#[test]
fn asks_and_answers_pack_and_refuse_garbage() {
    let ask = EnvAsk::ListDir {
        path: "/home/coder".into(),
    };
    let bytes = ask.pack().expect("it packs");
    assert_eq!(EnvAsk::unpack(&bytes), Ok(ask));
    assert_eq!(EnvAsk::unpack(b"not json"), Err(Broken::Unreadable));
    let bad = br#"{"op":"read_file","path":"../x"}"#;
    assert!(matches!(EnvAsk::unpack(bad), Err(Broken::Outside(_))));
    let invalid = EnvAsk::ListDir {
        path: "relative".into(),
    };
    assert_eq!(invalid.pack(), Err(Broken::Outside("relative".into())));
    let answer = EnvAnswer::WriteFile { bytes: 3 };
    let bytes = answer.pack().expect("it packs");
    assert_eq!(EnvAnswer::unpack(&bytes), Ok(answer));
    assert_eq!(EnvAnswer::unpack(b"{}"), Err(Broken::Unreadable));
}

#[test]
fn timeouts_are_clamped() {
    let exec = |timeout_secs| EnvAsk::Exec {
        command: "true".into(),
        args: None,
        cwd: None,
        timeout_secs,
    };
    assert_eq!(exec(None).timeout_secs(), 30);
    assert_eq!(exec(Some(0)).timeout_secs(), 1);
    assert_eq!(exec(Some(1)).timeout_secs(), 1);
    assert_eq!(exec(Some(45)).timeout_secs(), 45);
    let max = u32::try_from(EnvLimit::MaxTimeoutSecs.value()).expect("it fits");
    assert_eq!(exec(Some(max)).timeout_secs(), max);
    assert_eq!(exec(Some(u32::MAX)).timeout_secs(), max);
    let list = EnvAsk::ListDir {
        path: "/home/coder".into(),
    };
    assert_eq!(list.timeout_secs(), 30);
}
