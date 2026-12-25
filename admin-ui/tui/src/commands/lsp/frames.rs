//! The protocol's frames: a `Content-Length` header, an empty line, the JSON.

use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Result, Write};

use serde_json::Value;

/// Room for any script: a box keeps at most 64 KiB of rules.
enum Limit {
    Header,
    Body,
}

impl Limit {
    fn bytes(self) -> u64 {
        match self {
            Limit::Header => 8 * 1024,
            Limit::Body => 32 * 1024 * 1024,
        }
    }
}

/// Reads frames from one stream and writes them to another.
pub(super) struct Frames<In, Out> {
    input: BufReader<In>,
    output: Out,
}

impl<In: Read, Out: Write> Frames<In, Out> {
    pub(super) fn new(input: In, output: Out) -> Frames<In, Out> {
        Frames {
            input: BufReader::new(input),
            output,
        }
    }

    /// The next message, or nothing once the stream has ended.
    pub(super) fn read(&mut self) -> Result<Option<Vec<u8>>> {
        let mut length = None;
        loop {
            let mut line = String::new();
            let mut header = self.input.by_ref().take(Limit::Header.bytes());
            if header.read_line(&mut line)? == 0 {
                return Ok(None);
            }
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            match line.split_once(':') {
                Some((name, value)) if name.eq_ignore_ascii_case("content-length") => {
                    length = value.trim().parse::<u64>().ok();
                }
                Some(_) => {}
                None => return Err(Self::broken("a header has no colon")),
            }
        }
        let length = length
            .filter(|length| *length <= Limit::Body.bytes())
            .ok_or_else(|| Self::broken("no usable Content-Length"))?;
        let mut body = Vec::new();
        self.input.by_ref().take(length).read_to_end(&mut body)?;
        if u64::try_from(body.len()).ok() != Some(length) {
            return Err(Self::broken("the message was cut off"));
        }
        Ok(Some(body))
    }

    pub(super) fn write(&mut self, message: &Value) -> Result<()> {
        let body = message.to_string();
        write!(self.output, "Content-Length: {}\r\n\r\n{body}", body.len())?;
        self.output.flush()
    }

    fn broken(says: &str) -> Error {
        Error::new(ErrorKind::InvalidData, says)
    }
}
