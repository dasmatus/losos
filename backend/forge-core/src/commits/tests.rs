use super::{BranchSince, CommitPage, RestoreAsk, Restoring};
use crate::git::Commit;
use crate::pulls::Why;
use alloc::string::ToString;
use alloc::vec::Vec;
use serde_json::json;

struct Sample;

impl Sample {
    fn commit() -> Commit {
        Commit::build()
            .sha("a".repeat(40))
            .author_name("Eva".into())
            .author_email("eva@box".into())
            .date("2026-01-01T00:00:00Z".into())
            .subject("Plant the beans".into())
            .body("In May.".into())
            .done()
    }
}

#[test]
fn a_page_has_the_commit_its_parents_and_the_branch_it_is_on() {
    let page = |branch| {
        CommitPage::build()
            .commit(Sample::commit())
            .parents(["b".repeat(40)].into())
            .files(Vec::new())
            .branch(branch)
            .done()
            .json()
    };
    let since = BranchSince::new("main".into(), "cc".into(), 3);
    let shown = page(Some(since));
    assert_eq!(shown["subject"], "Plant the beans");
    assert_eq!(shown["body"], "In May.");
    assert_eq!(shown["parents"], json!(["b".repeat(40)]));
    assert_eq!(shown["files"], json!([]));
    assert_eq!(
        shown["branch"],
        json!({ "name": "main", "sha": "cc", "ahead_by": 3 })
    );
    assert_eq!(page(None)["branch"], json!(null));
}

#[test]
fn a_branch_goes_back_from_the_commit_the_person_saw() {
    let ask = RestoreAsk::new("main".to_string(), "aa".to_string());
    assert!(ask.check().is_ok() && ask.saw("aa").is_ok());
    assert_eq!(ask.saw("bb").unwrap_err().why(), Why::Conflict);
    let odd = RestoreAsk::new("--all".to_string(), "aa".to_string());
    assert_eq!(odd.check().unwrap_err().why(), Why::Bad);
}

#[test]
fn a_branch_goes_back_only_to_a_commit_of_its_own_that_differs() {
    let commit = Sample::commit();
    let restoring = Restoring::new("main", &commit);
    assert!(restoring.check(true, false).is_ok());
    let said = |holds, same| restoring.check(holds, same).unwrap_err().to_string();
    assert_eq!(said(false, false), "aaaaaaa is not a commit of main.");
    assert_eq!(
        said(true, true),
        "The files of main are already as they were at aaaaaaa."
    );
    let message = restoring.message();
    assert_eq!(
        message.lines().next(),
        Some("Go back to aaaaaaa: Plant the beans")
    );
    assert!(message.contains(&"a".repeat(40)));
}
