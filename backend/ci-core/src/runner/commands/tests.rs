use super::*;
use alloc::vec;
use alloc::vec::Vec;

#[test]
fn workflow_commands() {
    let mut parser = Parser::default();
    assert_eq!(parser.line("hello"), Command::Line("hello".into()));
    assert_eq!(
        parser.line("::add-mask::s3cret"),
        Command::Mask("s3cret".into())
    );
    assert_eq!(
        parser.line("::set-output name=v::1%0A2"),
        Command::Output("v".into(), "1\n2".into())
    );
    assert_eq!(
        parser.line("::error file=a.rs,line=3::bad%25"),
        Command::Annotation("error", "bad%".into())
    );
    assert_eq!(
        parser.line("::group::Build"),
        Command::Group("Build".into())
    );
    assert!(matches!(
        parser.line("::set-env name=A::b"),
        Command::Ignored(_)
    ));
    parser.line("::stop-commands::tok");
    assert_eq!(
        parser.line("::add-mask::x"),
        Command::Line("::add-mask::x".into())
    );
    parser.line("::tok::");
    assert_eq!(parser.line("::add-mask::x"), Command::Mask("x".into()));
}

#[test]
fn file_commands() {
    let text = "A=1\nB<<EOF\nline 1\nline=2\nEOF\n\nC=x=y\n";
    assert_eq!(
        Pairs::parse(text).unwrap(),
        vec![
            ("A".into(), "1".into()),
            ("B".into(), "line 1\nline=2".into()),
            ("C".into(), "x=y".into()),
        ]
    );
    assert!(Pairs::parse("D<<END\nnever").is_err());
    let mut masks = Masks::default();
    masks.add("abc");
    assert_eq!(masks.hide("token abc here"), "token *** here");
}

#[test]
fn what_reaches_the_log() {
    let mut masks = Masks::default();
    let mut parser = Parser::default();
    let shown: Vec<Option<String>> = [
        "::add-mask::abc",
        "::add-mask::",
        "say abc",
        "::group::abc",
        "::endgroup::",
        "::warning::abc",
        "::add-path::/x",
        "::echo::on",
        "::debug::abc",
        "::set-output name=v::abc",
    ]
    .iter()
    .map(|line| parser.line(line).log_line(&mut masks))
    .collect();
    let said = |text: &str| Some(text.to_string());
    assert_eq!(
        shown,
        vec![
            None,
            None,
            said("say ***"),
            said("##[group]***"),
            said("##[endgroup]"),
            said("##[warning]***"),
            said("##[warning]::add-path:: is switched off, as on GitHub; write to $GITHUB_PATH instead"),
            None,
            None,
            None,
        ]
    );
}

#[test]
fn env_and_path_files() {
    assert!(!Pairs::may_set("NODE_OPTIONS", "--require /x.js"));
    assert!(Pairs::may_set("NODE_OPTIONS", "--max-old-space-size=1"));
    assert_eq!(
        Pairs::path_entries("/a \n\n/b\n").collect::<Vec<_>>(),
        ["/a", "/b"]
    );
}
