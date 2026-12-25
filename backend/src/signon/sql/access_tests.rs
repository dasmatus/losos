//! The command line of `RqliteAt`, beside a call that does not need it.

use super::access::RqliteAt;
use clap::Parser;

#[derive(Parser)]
struct Program {
    #[arg(long, required_unless_present = "rqlite")]
    other: Option<String>,
    #[command(flatten)]
    rqlite: Option<RqliteAt>,
}

#[test]
fn a_call_without_rqlite_is_not_asked_for_it() {
    let given = Program::try_parse_from(["program", "--other", "call"]).unwrap();
    assert_eq!(given.other.as_deref(), Some("call"));
    assert!(given.rqlite.is_none());
    assert!(Program::try_parse_from(["program"]).is_err());
}

#[test]
fn rqlite_is_given_whole_or_not_at_all() {
    let whole = [
        "--rqlite=https://node",
        "--rqlite-password-file=pass",
        "--rqlite-cert=cert",
    ];
    let given = Program::try_parse_from(["program"].iter().chain(&whole)).unwrap();
    assert_eq!(*given.rqlite.unwrap().url(), "https://node");
    for left_out in 0..whole.len() {
        let mut rest = whole.to_vec();
        rest.remove(left_out);
        let asked = ["program", "--sessions=file"].iter().chain(&rest);
        assert!(Program::try_parse_from(asked).is_err(), "{rest:?}");
    }
}
