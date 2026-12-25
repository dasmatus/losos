use super::Ansi;

#[test]
fn strip_ansi_removes_csi_and_osc() {
    assert_eq!(Ansi::strip_ansi("\x1b[31mred\x1b[0m\r"), "red");
    assert_eq!(Ansi::strip_ansi("\x1b]0;title\x07text"), "text");
}
