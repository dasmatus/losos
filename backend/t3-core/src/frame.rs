//! The frames between the shim and the worker: a length of four bytes, big
//! endian, one byte for the kind, and a body of that length.

use alloc::string::String;
use alloc::vec::Vec;

use crate::pack::{Pack, Unpack};
use crate::{
    Broken, EnvAnswer, EnvAsk, FilePath, Gone, Have, Limit, Piece, Put, Root, Start, Stream,
};

/// How the agent ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// With this code.
    Code(i32),
    /// By this signal.
    Signal(i32),
}

/// One message. Frames take effect in the order they were sent, and that
/// order is what keeps the agent's words behind the files it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// Start the agent.
    Start(Start),
    /// It runs.
    Ready,
    /// Bytes of a stream.
    Bytes(Stream, Vec<u8>),
    /// No more bytes of a stream.
    End(Stream),
    /// Pass on a signal.
    Signal(i32),
    /// The agent has ended.
    Exit(Exit),
    /// A path that changed.
    Put(Put),
    /// Part of its content.
    PutMore(Piece),
    /// A path that is gone.
    Gone(Gone),
    /// Say when all before this has been done.
    Barrier(u32),
    /// It has.
    BarrierDone(u32),
    /// Listen on this loopback port and carry its connections back.
    Listen(u16),
    /// A new connection, by number, to this loopback port of the receiver.
    Dial(u32, u16),
    /// The session cannot go on; words for a person.
    Failed(String),
    /// Keep this folder in step too. The digest is of the sender's copy.
    Root(Root, [u8; 32]),
    /// What the worker has in it, when that differs.
    Have(Have),
    /// Send this file again and whole.
    Want(FilePath),
    /// The edge asks the machine's environment to do something.
    EnvAsk(EnvAsk),
    /// What the machine's environment did.
    EnvAnswer(EnvAnswer),
}

impl Frame {
    /// The bytes to send.
    ///
    /// # Errors
    /// The body is over the limit.
    pub fn write(&self) -> Result<Vec<u8>, Broken> {
        let (kind, body) = self.pack()?;
        if body.len() > Limit::Frame.bytes() {
            return Err(Broken::TooLong);
        }
        let length = u32::try_from(body.len()).map_err(|_| Broken::TooLong)?;
        Ok(Pack::default().number(length).byte(kind).rest(&body).body())
    }

    fn pack(&self) -> Result<(u8, Vec<u8>), Broken> {
        let pack = Pack::default();
        Ok(match self {
            Self::Start(start) => (1, start.pack()?),
            Self::Ready => (2, Vec::new()),
            Self::Bytes(Stream::Input, bytes) => (3, bytes.clone()),
            Self::End(Stream::Input) => (4, Vec::new()),
            Self::Bytes(Stream::Output, bytes) => (5, bytes.clone()),
            Self::Bytes(Stream::Errors, bytes) => (6, bytes.clone()),
            Self::Signal(number) => (7, number.to_be_bytes().to_vec()),
            Self::Exit(Exit::Code(code)) => (8, pack.byte(0).rest(&code.to_be_bytes()).body()),
            Self::Exit(Exit::Signal(number)) => {
                (8, pack.byte(1).rest(&number.to_be_bytes()).body())
            }
            Self::Put(put) => (9, put.pack()),
            Self::PutMore(piece) => (10, piece.pack()),
            Self::Gone(gone) => (11, gone.pack()),
            Self::Barrier(number) => (12, pack.number(*number).body()),
            Self::BarrierDone(number) => (13, pack.number(*number).body()),
            Self::Listen(port) => (14, pack.short(*port).body()),
            Self::Dial(number, port) => (15, pack.number(*number).short(*port).body()),
            Self::Bytes(Stream::Port(number), bytes) => {
                (16, pack.number(*number).rest(bytes).body())
            }
            Self::End(stream) => (17, pack.number(stream.number()).body()),
            Self::Failed(words) => (18, words.as_bytes().to_vec()),
            Self::Root(root, digest) => (19, pack.rest(digest).rest(&root.pack()?).body()),
            Self::Have(have) => (20, have.pack()),
            Self::Want(path) => (21, path.bytes().to_vec()),
            Self::EnvAsk(ask) => (22, ask.pack()?),
            Self::EnvAnswer(answer) => (23, answer.pack()?),
        })
    }

    pub(crate) fn unpack(kind: u8, body: &[u8]) -> Result<Self, Broken> {
        let mut body = Unpack::new(body);
        let frame = match kind {
            1 => Self::Start(Start::unpack(&body.rest())?),
            2 => Self::Ready,
            3 => Self::Bytes(Stream::Input, body.rest()),
            4 => Self::End(Stream::Input),
            5 => Self::Bytes(Stream::Output, body.rest()),
            6 => Self::Bytes(Stream::Errors, body.rest()),
            7 => Self::Signal(i32::from_be_bytes(body.array()?)),
            8 => {
                let signal = body.byte()? != 0;
                let number = i32::from_be_bytes(body.array()?);
                Self::Exit(if signal {
                    Exit::Signal(number)
                } else {
                    Exit::Code(number)
                })
            }
            9 => Self::Put(Put::unpack(&mut body)?),
            10 => Self::PutMore(Piece::unpack(&mut body)?),
            11 => Self::Gone(Gone::unpack(&mut body)?),
            12 => Self::Barrier(body.number()?),
            13 => Self::BarrierDone(body.number()?),
            14 => Self::Listen(body.short()?),
            15 => Self::Dial(body.number()?, body.short()?),
            16 => Self::Bytes(Stream::Port(body.number()?), body.rest()),
            17 => Self::End(Stream::of(body.number()?)),
            18 => Self::Failed(String::from_utf8_lossy(&body.rest()).into_owned()),
            19 => {
                let digest = body.array()?;
                Self::Root(Root::unpack(&body.rest())?, digest)
            }
            20 => Self::Have(Have::unpack(&mut body)?),
            21 => Self::Want(FilePath::new(body.rest())?),
            22 => Self::EnvAsk(EnvAsk::unpack(&body.rest())?),
            23 => Self::EnvAnswer(EnvAnswer::unpack(&body.rest())?),
            _ => return Err(Broken::UnknownKind(kind)),
        };
        body.end()?;
        Ok(frame)
    }
}
