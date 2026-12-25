use super::Ask;
use crate::{Program, Setting};

#[test]
fn a_rule_reads_the_password_the_name_and_the_time() {
    for (body, password, kept) in [
        ("password.len() >= 4", "🐟🐟🐟🐟", true),
        ("password.lowercase() == 5", "Žltý Kôň", true),
        ("password.uppercase() == 2", "Žltý Kôň", true),
        ("password.digits() >= 3", "river 42", false),
        ("password.symbols() == 1", "river 4-2", true),
        ("password.has(\"SHELL\")", "my sheLl", true),
        ("password.has([\"cola\", \"shell\"])", "my sheLl", true),
        ("password.times([\"a\", \"b\"]) == 3", "aAb", true),
        ("password.has([])", "anything", false),
        ("password.has(name)", "for-EVA", true),
        ("password.has(year)", "in 2025", true),
        ("now == 1766430000", "", true),
        ("password.matches(\"^\\\\p{Lu}.*\\\\d$\")", "Žaba-1", true),
        (
            "password.find_all(\"[0-9]+\") == [\"12\", \"3\"]",
            "a12b3",
            true,
        ),
        (
            "let seen = 0; for one in password { seen += 1; } seen == 3",
            "abc",
            true,
        ),
    ] {
        assert_eq!(Ask::kept(body, password), Ok(kept), "{body} on {password}");
    }
}

#[test]
fn rules_are_answered_in_order_and_share_what_stands_before_them() {
    let script = "
        // Words of ours
        let ours = [\"losos\", \"salmon\"];
        rule \"No word of ours\" { !password.has(ours) }
        rule \"A digit\" { password.digits() > 0 }
        rule `Long` { password.len() > 20 }";
    assert_eq!(
        Ask::judged(script, "salmon-1"),
        Ok([false, true, false].into())
    );
    let program = Program::read(script).expect("a script");
    let rules = program.judge("salmon-1", Ask::eva()).expect("answers");
    assert_eq!(rules[0].says(), "No word of ours");
    // The next password starts on an empty board.
    assert_eq!(
        program.judge("river", Ask::eva()).map(|all| all.len()),
        Ok(3)
    );
}

#[test]
fn a_mistake_is_named_with_its_line() {
    for (script, says) in [
        ("rule \"a\" {\n password.len( }", "line 2: "),
        (
            "rule \"a\" { true }\nrule \"b\" { nmae == \"\" }",
            "line 2: ",
        ),
        (
            "rule \"a\" {\n password.lenght() > 2 }",
            "line 2: there is no lenght",
        ),
        (
            "rule \"a\" { password.len() }",
            "\"a\" has to end in something true or false",
        ),
        ("rule \"\" { true }", "one line of 1 to 160"),
        (
            "rule \"a\" { password.matches(\"(\") }",
            "not a regular expression",
        ),
        ("rule password { true }", "line 1: "),
        ("rule \"a\" { password = \"b\"; true }", "line 1: "),
    ] {
        let why = Ask::judged(script, "river").expect_err(script);
        assert!(why.contains(says), "{script}: {why}");
    }
}

#[test]
fn no_message_repeats_the_password() {
    let secret = "quiet-river-7731";
    for body in [
        "password.parse_int() > 1",
        "let all = #{}; all[password].len() > 1",
        "password.matches(password + \"(\")",
        "let all = [1]; all[password]",
        "password - 1",
        "switch password { \"a\" => true }",
    ] {
        let why = Ask::kept(body, secret).expect_err(body);
        assert!(!why.contains("river"), "{body}: {why}");
    }
}

#[test]
fn nothing_ends_a_script_before_its_last_rule() {
    for early in [
        "return;",
        "exit();",
        "exit(1);",
        "if true { exit(); }",
        "throw 1;",
        "eval(\"1\");",
        "try { 1 } catch { 2 }",
        "import \"a\" as b;",
        "fn a() { 1 }",
    ] {
        let script = before_a_rule(early);
        assert!(Ask::judged(&script, "river").is_err(), "{early} is taken");
    }
}

fn before_a_rule(early: &str) -> alloc::string::String {
    alloc::format!("{early}\nrule \"a\" {{ false }}")
}

#[test]
fn a_script_that_does_not_end_or_grows_is_stopped() {
    for body in [
        "loop {}",
        "let all = []; loop { all.push(password); }",
        "let text = password; loop { text += text; }",
        "let text = \"\"; text.pad(100000000, '-'); true",
        "let all = []; all.pad(100000000, 1); true",
        "for at in 0..100000000000 { password.has(\"x\"); } true",
        "let n = 0; while n < 60 { password.matches(\"a{\" + n + \"}\"); n += 1; } true",
        "password.matches(\"((a{100}){100}){100}\")",
    ] {
        assert!(Ask::kept(body, "river").is_err(), "{body} ran");
    }
    let deep = "(".repeat(5000);
    assert!(Ask::kept(&deep, "river").is_err());
    let nested = alloc::format!("{}{} == []", "[".repeat(40), "]".repeat(40));
    assert!(Ask::kept(&nested, "river").is_err());
}

#[test]
fn the_year_turns_at_midnight_in_utc() {
    for (now, year) in [
        (0, 1970),
        (951_782_400, 2000),
        (1_767_225_599, 2025),
        (1_767_225_600, 2026),
        (u64::MAX, 9999),
    ] {
        assert_eq!(Setting::new("", now).year(), year, "{now}");
    }
}
