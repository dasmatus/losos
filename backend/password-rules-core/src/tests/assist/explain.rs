use super::Written;
use crate::{Assist, Program, Setting};
use alloc::string::String;
use losos_editor_core::Place;

#[test]
fn a_word_under_the_pointer_says_what_it_is() {
    for (script, shape) in [
        ("pass|word.len()", "password: string"),
        (
            "password.ha|s(1)",
            "has(word: string | int | array) -> bool",
        ),
        ("let ours = [1]; ou|rs.len()", "ours: array"),
        ("ru|le \"x\" { true }", "rule"),
        ("m|ax(1, 2)", "max(one: int, other: int) -> int"),
    ] {
        let written = Written::new(script);
        let hover = Assist::new(&written.script).hover(written.at).unwrap();
        assert_eq!(hover.shape(), shape, "{script}");
    }
    for script in ["\"pass|word\"", "// ru|le", "nobo|dy", "name.nobo|dy"] {
        let written = Written::new(script);
        assert_eq!(
            Assist::new(&written.script).hover(written.at),
            None,
            "{script}"
        );
    }
}

#[test]
fn a_call_knows_which_argument_is_written() {
    for (script, call) in [
        ("password.has(|)", Some(("has", 0))),
        ("password.has(\"a|\")", Some(("has", 0))),
        ("password.sub_string(1, |)", Some(("sub_string", 1))),
        ("password.sub_string(max(1, 2), |)", Some(("sub_string", 1))),
        ("password.sub_string(max(1, |", Some(("max", 1))),
        ("password.has([\"a\", \"b\", |])", Some(("has", 0))),
        ("password.sub_string((1 + |", Some(("sub_string", 0))),
        ("password.len(|)", None),
        ("password.has(1)|", None),
        ("rule \"x\" { |", None),
    ] {
        let written = Written::new(script);
        let found = Assist::new(&written.script).call(written.at);
        let found = found.map(|call| (call.name().clone(), call.argument()));
        let call = call.map(|(name, argument)| (String::from(name), argument));
        assert_eq!(found, call, "{script}");
    }
}

#[test]
fn the_rules_of_a_script_are_listed() {
    let script = "let a = 1;\nrule \"One\" { if a == 1 { true } else { false } }\nrule \"Two\" { ";
    let assist = Assist::new(script);
    let rules = assist.sentences();
    let says: alloc::vec::Vec<_> = rules.iter().map(|rule| rule.says().as_str()).collect();
    assert_eq!(says, ["One", "Two"]);
    assert_eq!(Place::new(script).line(rules[0].range().end), (1, 48));
}

#[test]
fn a_flaw_marks_the_word_it_is_about() {
    for (script, marked) in [
        ("rule \"x\" {\n  password.lenght() > 2\n}", "lenght"),
        ("rule \"x\" {\n  pasword.len() > 2\n}", "pasword"),
        ("rule \"x\" { password.len( }", "}"),
        ("rule \"🥚\" { 1 }", "\"🥚\""),
        ("rule \"x\" { true", "true"),
    ] {
        let flaw = Program::read(script)
            .and_then(|program| program.judge("x", Setting::new("eva", 0)))
            .unwrap_err();
        let range = Assist::new(script).mark(flaw.line().unwrap(), flaw.column().unwrap_or(1));
        let units: alloc::vec::Vec<u16> = script.encode_utf16().collect();
        let text = alloc::string::String::from_utf16_lossy(&units[range]);
        assert_eq!(text, marked, "{script}: {}", flaw.sentence());
    }
}

#[test]
fn lines_and_offsets_agree() {
    let script = "a🥚b\n\nc";
    let place = Place::new(script);
    for (units, line) in [
        (0, (0, 0)),
        (3, (0, 3)),
        (4, (0, 4)),
        (5, (1, 0)),
        (6, (2, 0)),
        (7, (2, 1)),
    ] {
        assert_eq!(place.line(units), line);
        assert_eq!(place.offset(line.0, line.1), units);
    }
    assert_eq!(place.offset(0, 99), 4);
    assert_eq!(place.offset(9, 9), 7);
}

/// An editor asks at every place while a script is written.
#[test]
fn no_place_in_any_unfinished_script_stops_it() {
    let script = "let 🥚 = #{a: [1, \"é\"]}; rule \"x\" { for (a, b) in 🥚.a { } if password[0] == 'c' {}}} ))]";
    for (cut, _) in script.char_indices() {
        for text in [&script[..cut], &script[cut..]] {
            let assist = Assist::new(text);
            for units in 0..=text.encode_utf16().count() + 1 {
                let _ = (
                    assist.offers(units),
                    assist.hover(units),
                    assist.call(units),
                );
            }
            let _ = (assist.sentences(), assist.mark(1, cut));
        }
    }
}
