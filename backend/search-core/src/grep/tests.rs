use super::Grep;
use alloc::string::ToString;

#[test]
fn parses_grep_output() {
    let out = b"HEAD:a b.txt\x001\x00hello Tax\nHEAD:d/x:y.md\x0012\x00tax rate\n";
    assert_eq!(
        Grep::rows(out),
        [
            ("a b.txt".to_string(), 1, "hello Tax".to_string()),
            ("d/x:y.md".to_string(), 12, "tax rate".to_string()),
        ]
    );
    assert_eq!(
        Grep::rows(b"garbage"),
        [] as [(alloc::string::String, u64, alloc::string::String); 0]
    );
}

#[test]
fn every_term_must_match() {
    let args = Grep::args(&["tax".to_string(), "-x".to_string()]);
    assert_eq!(
        args[7..],
        [
            "--max-count=2",
            "-e",
            "tax",
            "--and",
            "-e",
            "-x",
            "HEAD",
            "--"
        ]
    );
}
