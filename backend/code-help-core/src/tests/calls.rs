use alloc::string::String;

use losos_editor_core::Language;

use super::Written;

/// The name of the call around the cursor and the argument being written.
fn call(format: &str, text: &str) -> Option<(String, usize)> {
    let written = Written::new(format, text);
    let call = written.draft.call(written.at)?;
    Some((call.name().clone(), call.argument()))
}

#[test]
fn a_call_shows_the_argument_being_written() {
    let is = |script, name: &str, argument| {
        assert_eq!(
            call("javascript", script),
            Some((name.into(), argument)),
            "{script}"
        );
    };
    is("losos.metric(|", "metric", 0);
    is("losos.metric(\"uptime.days\", |)", "metric", 1);
    is("losos.metric(\"uptime.days\", { days: | })", "metric", 1);
    is("setTimeout(() => 1, |)", "setTimeout", 1);
}

#[test]
fn no_call_is_shown_outside_its_brackets() {
    for script in [
        "losos.metric()|",
        "unknown(|)",
        "setTimeout(() => { | }, 1)",
        "(|)",
    ] {
        assert_eq!(call("javascript", script), None, "{script}");
    }
}
