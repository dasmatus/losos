//! Neither end believes the other when a path leads out.

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::symlink;

use losos_t3_core::{Exit, FilePath, Frame, Root, Sort};

use super::door::Door;
use super::liar::Liar;
use super::stage::Stage;

/// A symlink the agent made is a symlink on the edge, not a way out.
#[test]
fn an_agent_cannot_write_through_a_symlink() {
    let stage = Stage::new();
    let outside = stage.on_edge("../outside");
    fs::create_dir(&outside).unwrap();
    let script = "mkdir ../outside; ln -s ../outside out; echo 1 > out/file; echo done";
    let output = stage.claude(script).output().unwrap();
    assert_eq!(output.stdout, b"done\n");
    assert!(stage.on_edge("out").is_symlink());
    assert!(stage.on_worker("../outside/file").exists());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

/// The same for a link the owner made on the edge.
#[test]
fn the_edge_does_not_read_through_a_symlink() {
    let stage = Stage::new();
    fs::write(stage.on_edge("../secret"), "1").unwrap();
    symlink("../secret", stage.on_edge("link")).unwrap();
    let output = stage.claude("cat link 2>/dev/null || echo no").output();
    assert_eq!(output.unwrap().stdout, b"no\n");
}

/// A worker somebody took over names files the session has no part in.
#[test]
fn the_edge_refuses_paths_of_a_lying_worker() {
    let stage = Stage::new();
    let home = fs::canonicalize(stage.on_edge("..")).unwrap();
    let target = format!("{}/.bashrc", home.display());
    let output = Liar::answer(&stage, "true", move |mut stream| {
        for frame in Liar::file(&target) {
            stream.write_all(&frame.write().unwrap()).unwrap();
        }
        let _ = Liar::send(&mut stream, &Frame::Exit(Exit::Code(0)));
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
    });
    assert_eq!(output.status.code(), Some(69));
    assert!(!stage.on_edge("../.bashrc").exists());
}

/// And an edge that asks the same of a worker.
#[test]
fn the_worker_refuses_paths_of_a_lying_edge() {
    let stage = Stage::new();
    let home = fs::canonicalize(stage.on_edge("..")).unwrap();
    let home = home.display();
    let work = FilePath::new(format!("{home}/work")).unwrap();
    let mut stream = Door::dial(stage.address(), Stage::secret("the token")).unwrap();
    let mut frames = vec![Frame::Root(Root::new(work, Sort::Project), [0; 32])];
    frames.extend(Liar::file(&format!("{home}/work/fine")));
    frames.extend(Liar::file(&format!("{home}/.bashrc")));
    for frame in frames {
        stream.write_all(&frame.write().unwrap()).unwrap();
    }
    let failed = std::iter::from_fn(|| Liar::receive(&mut stream))
        .find(|frame| matches!(frame, Frame::Failed(_)));
    assert!(failed.is_some());
    assert!(stage.on_worker("fine").exists());
    assert!(!stage.on_worker("../.bashrc").exists());
}
