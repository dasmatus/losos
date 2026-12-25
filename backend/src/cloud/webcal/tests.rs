use super::*;
use std::os::unix::fs::PermissionsExt;

/// A stand-in for curl that prints a body and the write-out line, so
/// the parsing is tested without a network.
fn fake_curl(dir: &Path, body: &str, tail: &str, code: i32) -> String {
    let p = dir.join("curl");
    std::fs::write(
        &p,
        format!(
            "#!/bin/sh\nprintf '%s' '{body}'\nprintf '\\n<<losos-webcal>>{tail}'\nexit {code}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p.to_string_lossy().into_owned()
}

#[test]
fn a_read_comes_back_with_its_status_and_validators() {
    let dir = tempfile::tempdir().unwrap();
    let c = fake_curl(
        dir.path(),
        "BEGIN:VCALENDAR",
        "200\t\"v1\"\tWed, 21 Oct 2026 07:28:00 GMT",
        0,
    );
    let a = curl(
        &c,
        &Request {
            url: "https://f.example/a.ics".into(),
            ..Default::default()
        },
    );
    assert_eq!(a.status, 200);
    assert_eq!(a.etag, "\"v1\"");
    assert_eq!(a.last_modified, "Wed, 21 Oct 2026 07:28:00 GMT");
    assert_eq!(a.body, b"BEGIN:VCALENDAR");
    assert_eq!(a.error, "");
    // Through the fetcher's own protocol.
    let mut out = Vec::new();
    serve_one(
        &c,
        &b"{\"url\":\"webcal://f.example/a.ics\"}\n"[..],
        &mut out,
    )
    .unwrap();
    let nl = out.iter().position(|b| *b == b'\n').unwrap();
    let head: Answer = serde_json::from_slice(&out[..nl]).unwrap();
    assert_eq!(head.status, 200);
    assert_eq!(&out[nl + 1..], b"BEGIN:VCALENDAR");
    let c = fake_curl(dir.path(), "", "000\t\t", 6);
    let a = curl(
        &c,
        &Request {
            url: "https://nowhere.example/".into(),
            ..Default::default()
        },
    );
    assert_eq!(a.error, "the server's name was not found");
    assert_eq!(a.body, [] as [u8; 0]);
}
