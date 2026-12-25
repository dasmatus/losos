use super::Lines;
use alloc::string::ToString;
use alloc::vec::Vec;

#[test]
fn pieces_become_lines() {
    let mut lines = Lines::default();
    let mut got = Vec::new();
    let mut out = |line: &str| got.push(line.to_string());
    lines.push("on", &mut out);
    lines.push("e\r\n\ntwo\nthr", &mut out);
    lines.flush(&mut out);
    lines.flush(&mut out);
    assert_eq!(got, ["one", "", "two", "thr"]);
}
