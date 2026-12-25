use super::*;
use crate::wire::Push;

#[test]
fn a_refused_push_names_every_ref_with_the_reason_in_the_band_git_asked_for() {
    let zero = "0".repeat(40);
    let a = "a".repeat(40);
    let mut body = PktLine::of(&format!(
        "{zero} {a} refs/heads/main\0report-status side-band-64k quiet\n"
    ));
    body.extend(PktLine::of(&format!("{zero} {a} refs/heads/hours\n")));
    body.extend_from_slice(PktLine::flush());
    let caps = Push::capabilities(&body);
    assert_eq!(caps, ["report-status", "side-band-64k", "quiet"]);
    let refs = Push::refs(&body).unwrap();

    let plain = RefusedPush::report(&refs, &[], "Not\nhere.");
    let mut want = PktLine::of("unpack ok\n");
    want.extend(PktLine::of("ng refs/heads/main Not here.\n"));
    want.extend(PktLine::of("ng refs/heads/hours Not here.\n"));
    want.extend_from_slice(PktLine::flush());
    assert_eq!(plain, want);

    // In the side band: the reason on 2, the report on 1, then a flush.
    let banded = RefusedPush::report(&refs, &caps, "Not\nhere.");
    let mut expect = b"000f\x02Not here.\n".to_vec();
    expect.extend(format!("{:04x}", want.len() + 5).into_bytes());
    expect.push(1);
    expect.extend_from_slice(&want);
    expect.extend_from_slice(PktLine::flush());
    assert_eq!(banded, expect);
    assert_eq!(Push::capabilities(b"0000"), [] as [String; 0]);
}
