use super::*;

#[test]
fn only_the_units_own_words_are_read() {
    let args = Journal("losos-rebuild-1-2-3".to_string()).args(Lines::Ending);
    assert!(args.contains(&"_SYSTEMD_UNIT=losos-rebuild-1-2-3.service".to_string()));
    assert!(
        args.iter().all(|arg| !arg.starts_with("--unit")),
        "{args:?}"
    );
}
