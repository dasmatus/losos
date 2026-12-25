//! What a page must say before its recording is taken: a call, who it is in
//! that call, and an address ffmpeg may send to.

use alloc::string::String;

use super::{Hello, Rtmp};
use crate::ids::{CallId, ParticipantId, UserId};
use crate::refusal::Refusal;

/// A stream asked for, not yet allowed by the call.
#[derive(Debug, PartialEq, Eq)]
pub struct Asked {
    pub call: CallId,
    pub pid: ParticipantId,
    pub user: UserId,
    pub rtmp: String,
}

impl Asked {
    /// Read the page's first message; `user` is who nginx says is asking.
    /// # Errors
    /// The code the page is told, for the first thing that is wrong.
    pub fn read(first: &str, user: Result<UserId, Refusal>) -> Result<Self, &'static str> {
        let hello: Hello = serde_json::from_str(first).map_err(|_| "badMessage")?;
        if !Rtmp::valid(&hello.rtmp) {
            return Err("badAddress");
        }
        Ok(Asked {
            call: CallId::parse(&hello.call).map_err(Refusal::code)?,
            pid: hello.pid,
            user: user.map_err(Refusal::code)?,
            rtmp: hello.rtmp,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::format;

    use super::*;

    impl Asked {
        fn hello(call: &str, rtmp: &str) -> String {
            format!(r#"{{"call":"{call}","pid":3,"rtmp":"{rtmp}"}}"#)
        }

        fn eva() -> Result<UserId, Refusal> {
            UserId::parse("@eva:b")
        }
    }

    #[test]
    fn a_whole_hello_is_taken() {
        let call = "0".repeat(32);
        let asked = Asked::read(&Asked::hello(&call, "rtmp://h/live/key"), Asked::eva());
        let wanted = Asked {
            call: CallId(call),
            pid: 3,
            user: Asked::eva().unwrap(),
            rtmp: "rtmp://h/live/key".into(),
        };
        assert_eq!(asked, Ok(wanted));
    }

    #[test]
    fn the_first_thing_wrong_is_what_the_page_hears() {
        let (call, nobody) = ("0".repeat(32), Err(Refusal::Unauthenticated));
        let good = "rtmp://h/live/key";
        assert_eq!(Asked::read("{}", nobody.clone()), Err("badMessage"));
        let read = |call: &str, rtmp: &str| Asked::read(&Asked::hello(call, rtmp), nobody.clone());
        assert_eq!(read("short", "http://h/live"), Err("badAddress"));
        assert_eq!(read("short", good), Err("noSuchCall"));
        assert_eq!(read(&call, good), Err("unauthenticated"));
    }
}
