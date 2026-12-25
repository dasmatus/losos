use super::*;

#[test]
fn the_policy_names_the_script_and_nothing_else_runs() {
    let script = PAGE_CSP
        .split("; ")
        .find(|d| d.starts_with("script-src "))
        .unwrap();
    assert!(script.starts_with("script-src 'sha256-"), "{script}");
    assert!(!script.contains("unsafe"), "{script}");
    assert!(PAGE_CSP.contains("connect-src 'self'"));
}

#[test]
fn no_words_break_out_of_their_attribute() {
    for lang in [Lang::En, Lang::Sk, Lang::De] {
        let w = words(lang);
        for s in [
            w.said_lost,
            w.said_found,
            w.said_unknown,
            w.said_failed,
            w.title,
            w.lead,
            w.why,
        ] {
            assert!(
                !s.contains('"') && !s.contains('<') && !s.contains('&'),
                "{s}"
            );
        }
    }
}
