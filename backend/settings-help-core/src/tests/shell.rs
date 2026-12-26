use alloc::{string::String, vec::Vec};

use losos_editor_core::Language;

use super::Cursor;
use crate::Command;

fn offered(marked: &str) -> (Vec<String>, String) {
    let (text, at) = Cursor::cut(marked);
    Cursor::offered(&Command::new(text.clone()), &text, at)
}

fn flaws(text: &str) -> Vec<(String, String)> {
    Cursor::flaws(&Command::new(text.into()), text)
}

#[test]
fn a_command_is_offered_where_one_can_start() {
    for marked in [
        "ec|",
        "ls; ec|",
        "ls | sort | ec|x",
        "if ec|",
        "a=$(ec|",
        "x && ec|",
    ] {
        let last = marked.rfind('|').expect("a cursor");
        let text: String = [&marked[..last], &marked[last + 1..]].concat();
        let language = Command::new(text.clone());
        let (names, _) = Cursor::offered(&language, &text, last);
        assert!(names.contains(&"echo".into()), "{marked}");
    }
    for marked in ["ls ec|", "echo 'ec|", "# ec|", "echo \"ec|", "ls > ec|"] {
        assert_eq!(offered(marked).0.len(), 0, "{marked}");
    }
}

#[test]
fn a_dollar_offers_the_variables() {
    let (names, over) = offered("NAME=x; for i in 1 2; do echo $|; done; read line");
    assert_eq!(names, ["NAME", "i", "line", "HOME", "PATH", "PWD"]);
    assert_eq!(over, "");
    let (names, over) = offered("COUNT=1; echo \"${CO|}\"");
    assert_eq!((names[0].as_str(), over.as_str()), ("COUNT", "CO"));
}

#[test]
fn a_word_tells_what_it_does() {
    let hover = |marked: &str| {
        let (text, at) = Cursor::cut(marked);
        Command::new(text).hover(at)
    };
    let echo = hover("ec|ho hi").expect("a hover");
    assert_eq!(echo.about().as_deref(), Some("settingsHelp.sh.echo"));
    assert!(hover("ls ec|ho").is_none());
    assert!(hover("echo $HO|ME").is_some());
}

#[test]
fn what_a_shell_reads_has_no_mistake() {
    let fine = [
        "echo hi",
        "if [ -f a ]; then echo a; elif test b; then b; else c; fi",
        "for i in 1 2; do echo \"$i $(date \"+%H\")\"; done | sort > out 2>&1",
        "for i\ndo echo $i\ndone",
        "while read -r line; do echo \"${line%%\"x\"}\"; done < file",
        "case $1 in a|b) echo a;; (c) echo c ;; *) ;; esac",
        "case x in esac",
        "f() { echo done; }; f fi",
        "(cd /tmp && ls) || { echo no; exit 1; }",
        "cat <<END\nit's $(fine\nEND\necho \"ok\"",
        "echo $((1 + (2 * 3))) `date` \"`date`\"",
        "echo it\\'s # don't",
        "echo a}b { }",
        "find . -name '*.py' -exec wc -l {} \\;",
        "X=1 Y=\"a b\" env",
        "awk '{ print $1 }' < in",
        "if (true) then echo; fi",
        "! true; echo ${#x} ${x:-'}'}",
        "a=(1 2)",
        "cat <<A <<B\n(\nA\n)\nB\n",
    ];
    for text in fine {
        assert_eq!(flaws(text).len(), 0, "{text}: {:?}", flaws(text));
    }
}

#[test]
fn what_a_shell_refuses_is_named_at_its_place() {
    let cases = [
        ("echo 'a", "quote", "'"),
        ("echo \"a", "quote", "\""),
        ("if true; then echo", "open", "if"),
        ("for i in 1; do (echo; done", "open", "("),
        ("echo $(date", "open", "$("),
        ("echo; done", "stray", "done"),
        ("echo )", "stray", ")"),
        ("if true; echo; fi", "missing", "fi"),
        ("while true; echo; done", "missing", "done"),
        ("true; then echo", "stray", "then"),
    ];
    for (text, name, under) in cases {
        let expected = (alloc::format!("settingsHelp.sh.flaw.{name}"), under.into());
        assert_eq!(flaws(text), [expected], "{text}");
    }
}
