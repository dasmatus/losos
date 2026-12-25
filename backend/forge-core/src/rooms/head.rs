//! The head of the one request the events socket takes, `POST /events`,
//! read a line at a time.

/// What to do after a line of the head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadStep {
    /// Read the next line.
    More,
    /// The head is over; the body follows.
    Body,
    /// Not the request the socket takes.
    NotFound,
}

/// A request's head as far as it was read.
#[derive(Debug, Default)]
pub struct EventHead {
    asked: bool,
    length: Option<usize>,
}

impl EventHead {
    /// The largest event body taken.
    fn largest() -> usize {
        64 * 1024
    }

    /// Take in one line, with or without its line end.
    pub fn line(&mut self, line: &str) -> HeadStep {
        let line = line.trim_end();
        if !self.asked {
            self.asked = true;
            return if line.starts_with("POST /events ") {
                HeadStep::More
            } else {
                HeadStep::NotFound
            };
        }
        if line.is_empty() {
            return HeadStep::Body;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                self.length = value.trim().parse::<usize>().ok();
            }
        }
        HeadStep::More
    }

    /// How long the body is, `None` when the head does not say or it is too
    /// large to take.
    #[must_use]
    pub fn body_length(&self) -> Option<usize> {
        self.length.filter(|n| *n <= Self::largest())
    }
}

/// The answers of the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventAnswer {
    Taken,
    NotFound,
    TooLarge,
}

impl EventAnswer {
    /// The whole answer, as it goes over the socket.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            EventAnswer::Taken => "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n",
            EventAnswer::NotFound => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n",
            EventAnswer::TooLarge => "HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\n\r\n",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_is_read_to_its_empty_line() {
        let mut head = EventHead::default();
        assert_eq!(head.line("POST /events HTTP/1.1\r\n"), HeadStep::More);
        assert_eq!(head.line("Host: localhost\r\n"), HeadStep::More);
        assert_eq!(head.line("content-length : 12\r\n"), HeadStep::More);
        assert_eq!(head.line("\r\n"), HeadStep::Body);
        assert_eq!(head.body_length(), Some(12));
    }

    #[test]
    fn another_request_and_a_large_body_are_refused() {
        let mut head = EventHead::default();
        assert_eq!(head.line("GET /events HTTP/1.1\r\n"), HeadStep::NotFound);
        for (length, taken) in [("65536", true), ("65537", false), ("many", false)] {
            let mut head = EventHead::default();
            head.line("POST /events HTTP/1.1");
            head.line(&alloc::format!("Content-Length: {length}"));
            assert_eq!(head.body_length().is_some(), taken, "{length}");
        }
        assert_eq!(EventHead::default().body_length(), None);
    }
}
