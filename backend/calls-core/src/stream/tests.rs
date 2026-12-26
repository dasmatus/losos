//! Where a stream may go, and what the logs keep of it.

use std::format;

use super::*;

#[test]
fn only_plain_rtmp_addresses_are_streamed_to() {
    assert!(Rtmp::valid("rtmp://a.rtmp.youtube.com/live2/abcd-efgh"));
    assert!(Rtmp::valid("rtmps://live.example:443/app/key?x=1"));
    assert!(!Rtmp::valid("rtmp://host"));
    assert!(!Rtmp::valid("rtmp:///key"));
    assert!(!Rtmp::valid("http://host/live"));
    assert!(!Rtmp::valid("file:///etc/passwd"));
    assert!(!Rtmp::valid("rtmp://host/live key"));
    assert!(!Rtmp::valid("rtmp://host/a|tee"));
    assert!(!Rtmp::valid("-i rtmp://host/a"));
    assert!(!Rtmp::valid(&format!("rtmp://host/{}", "k".repeat(1100))));
}

#[test]
fn the_address_is_the_last_argument_and_cut_from_logs() {
    let args = Rtmp::ffmpeg_args("rtmp://h/live/secret");
    assert_eq!(
        args.last().map(String::as_str),
        Some("rtmp://h/live/secret")
    );
    assert_eq!(args.iter().filter(|a| a.contains("secret")).count(), 1);
    assert!(args.windows(2).any(|w| w[0] == "-i" && w[1] == "pipe:0"));
    assert_eq!(
        Rtmp::redact(
            "rtmp://h/live/secret: Connection refused",
            "rtmp://h/live/secret"
        ),
        "<address>: Connection refused"
    );
}
