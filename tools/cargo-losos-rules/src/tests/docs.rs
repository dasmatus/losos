//! Rule 3, doc comment length.

use crate::docs::DocCommentCheck;

#[test]
fn five_lines_pass_and_six_do_not() {
    let five = "/// one\n".repeat(5) + "struct Thing;\n";
    assert_eq!(
        DocCommentCheck::check(&five),
        [] as [crate::rule::Finding; 0]
    );
    let six = "/// one\n".repeat(6) + "struct Thing;\n";
    let found = DocCommentCheck::check(&six);
    assert_eq!(found.len(), 1);
    assert_eq!(*found[0].what(), "line 1: doc comment of 6 lines");
}

#[test]
fn inner_doc_and_block_doc_count_too() {
    assert_eq!(DocCommentCheck::check(&"//! one\n".repeat(6)).len(), 1);
    let block = "/**\n a\n b\n c\n d\n e\n*/\nstruct Thing;\n";
    assert_eq!(DocCommentCheck::check(block).len(), 1);
    assert_eq!(
        DocCommentCheck::check("/** short */\nstruct Thing;\n"),
        [] as [crate::rule::Finding; 0]
    );
}

#[test]
fn plain_comments_and_separate_runs_do_not_count() {
    assert_eq!(
        DocCommentCheck::check(&"// plain\n".repeat(9)),
        [] as [crate::rule::Finding; 0]
    );
    assert_eq!(
        DocCommentCheck::check(&"//// banner\n".repeat(9)),
        [] as [crate::rule::Finding; 0]
    );
    let two_runs = "//! one\n".repeat(3) + &"/// two\n".repeat(3);
    assert_eq!(
        DocCommentCheck::check(&two_runs),
        [] as [crate::rule::Finding; 0]
    );
}
