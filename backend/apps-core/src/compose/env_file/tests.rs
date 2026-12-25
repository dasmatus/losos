use super::EnvFile;
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

#[test]
fn lines_are_settings_and_the_rest_is_left_out() {
    let read = EnvFile::parse(
        "# comment\n\nMODE=prod\nexport A = 1\nNAME=\"two words\"\nB='x'\nNOTHING\n=x\nURL=a=b\n",
    );
    let want = [
        ("MODE", "prod"),
        ("A", "1"),
        ("NAME", "two words"),
        ("B", "x"),
        ("URL", "a=b"),
    ];
    let want: Vec<(String, String)> = want
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    assert_eq!(read, want);
}
