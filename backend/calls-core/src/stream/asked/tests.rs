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
        call: CallId::new(call),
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
