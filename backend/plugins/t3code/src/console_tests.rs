use super::Console;
use crate::Code;

struct Said;

impl Said {
    fn code(stdout: &str) -> Option<alloc::string::String> {
        match Console::read(stdout.as_bytes()) {
            Console::Waiting(code) => Some(code.url()),
            Console::Quiet | Console::Connected => None,
        }
    }
}

#[test]
fn a_code_is_read_from_what_t3_connect_prints() {
    let plain = "Sign in to T3 Connect. Open on any device:\n  \
        https://accounts.t3.codes/device?user_code=BGBW-THGW\nCode: BGBW-THGW\n\
        Waiting for approval. Expires in 10 min. Ctrl+C cancels.\n";
    let url = "https://accounts.t3.codes/device?user_code=BGBW-THGW";
    assert_eq!(Said::code(plain).as_deref(), Some(url));
    for line in [
        "[   42.123456] npx[812]: Code: BGBW-THGW\r\n",
        "t3code-1 login: [  612.345678] losos-t3code[1234]: Code: BGBW-THGW\r\n",
        "Dec 24 20:00:00 t3code-1 npx[812]: Code: BGBW-THGW\r\n",
        "\x1b[1mCode: \x1b[32mBGBW-THGW\x1b[0m\r\n",
    ] {
        assert_eq!(Said::code(line).as_deref(), Some(url), "{line:?}");
    }
}

#[test]
fn the_last_code_or_marker_counts() {
    let said = |stdout: &str| Console::read(stdout.as_bytes());
    let fresh = "Code: AAAA-1111\nCode: BBBB-2222\nWaiting\n";
    assert_eq!(
        said(fresh),
        Console::Waiting(Code::parse("BBBB-2222").unwrap())
    );
    assert_eq!(
        said("Code: AAAA-1111\n[  123.456789] losos-t3code[1234]: losos-t3code: connected\r\nlogin:\n"),
        Console::Connected
    );
    assert_eq!(
        said("losos-t3code: connected\nCode: AAAA-1111\n"),
        Console::Waiting(Code::parse("AAAA-1111").unwrap())
    );
    assert_eq!(said("booting\n"), Console::Quiet);
}

#[test]
fn a_forged_link_or_an_odd_code_is_ignored() {
    for forged in [
        "https://evil.example/device?user_code=BGBW-THGW",
        "https://accounts.t3.codes/device?user_code=BGBW-THGW",
        "Code: https://evil.example/",
        "Code: BGBW-THGW&next=https://evil.example",
        "Code: bgbw-thgw",
        "Code: BGBW-THGWX",
        "Code: BGBWTHGW",
        "Code: BGB\u{212a}-THG",
        "Code: BGBW-THGW-AAAA",
        "Exit Code: BGBW-THGW",
        "losos-t3code: connected to nothing",
        "not losos-t3code: connected",
    ] {
        assert_eq!(Console::read(forged.as_bytes()), Console::Quiet, "{forged}");
    }
}
