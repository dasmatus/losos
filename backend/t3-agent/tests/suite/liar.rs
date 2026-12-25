//! A worker that somebody took over: it says what it likes to the shim.

use std::fs;
use std::io::{self, Read, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::Output;
use std::thread;

use losos_t3_core::{Answer, FilePath, Frame, Head, Kind, Piece, Put, Reading, Stamp};

use super::stage::Stage;

pub(crate) struct Liar;

impl Liar {
    /// Run Claude with `words` while `lie` answers in place of the box.
    pub(crate) fn answer(
        stage: &Stage,
        words: &str,
        lie: impl FnOnce(UnixStream) + Send + 'static,
    ) -> Output {
        let socket = stage.on_edge("../../liar.sock");
        let config = format!(r#"{{"door":"{}"}}"#, socket.display());
        fs::write(stage.on_edge("../../liar.json"), config).unwrap();
        let listener = UnixListener::bind(&socket).unwrap();
        let liar = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut byte = [0];
            while byte != *b"\n" {
                stream.read_exact(&mut byte).unwrap();
            }
            let answer = Answer::Box("liar".into()).line();
            stream.write_all(answer.as_bytes()).unwrap();
            lie(stream);
        });
        let mut shim = stage.claude(words);
        let shim = shim.env("LOSOS_T3_CONFIG", stage.on_edge("../../liar.json"));
        let output = shim.output().unwrap();
        liar.join().unwrap();
        output
    }

    pub(crate) fn send(stream: &mut UnixStream, frame: &Frame) -> io::Result<()> {
        stream.write_all(&frame.write().unwrap())
    }

    /// The next frame, or nothing when the other end hung up.
    pub(crate) fn receive(stream: &mut impl Read) -> Option<Frame> {
        let mut head = [0; 5];
        stream.read_exact(&mut head).ok()?;
        let head = Head::read(head).unwrap();
        let mut body = vec![0; head.length()];
        stream.read_exact(&mut body).ok()?;
        Some(head.frame(&body).unwrap())
    }

    /// The put of a file that is said to be `size` bytes long.
    pub(crate) fn put(path: &str, size: u64, whole: bool) -> Frame {
        let path = FilePath::new(path).unwrap();
        let stamp = Stamp::new(0o644, Kind::File { size, changed: 1 });
        Frame::Put(Put::new(path, None, stamp, whole))
    }

    /// A whole empty file.
    pub(crate) fn file(path: &str) -> [Frame; 2] {
        let end = Piece::End(Reading::default().end().digest());
        [Self::put(path, 0, true), Frame::PutMore(end)]
    }
}
