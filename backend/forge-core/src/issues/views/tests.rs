use super::*;
use crate::records::Stage;
use crate::repos::sample::Sample;
use alloc::string::String;

#[test]
fn a_pull_request_is_an_issue_with_its_branches() {
    let mut issue = Issue::build()
        .id(1)
        .repo_id(1)
        .number(7)
        .poster("eva".into())
        .title("Water the beans".into())
        .body(String::new())
        .closed(false)
        .is_pull(false)
        .head_branch(Some("beans".into()))
        .base_branch(Some("main".into()))
        .merged(false)
        .merge_commit(None)
        .created(String::new())
        .updated(String::new())
        .closed_at(None)
        .head_sha(None)
        .base_sha(None)
        .merged_by(None)
        .merged_at(None)
        .stage(Stage::Ready)
        .labels(Vec::new())
        .assignees(["eva".into()].to_vec())
        .done();
    let file = Attachment::build()
        .uuid("0a-1b".into())
        .issue_id(1)
        .comment_id(None)
        .name("beans.png".into())
        .size(3)
        .created(String::new())
        .done();
    let repo = Sample::repo("matus", "garden");
    let plain = IssueViews::issue("/repos", &repo, &issue, &[file]);
    assert_eq!(plain["html_url"], "/repos/matus/garden/issues/7");
    assert_eq!(plain["state"], "open");
    assert_eq!(plain["assignees"][0]["login"], "eva");
    assert!(plain.get("pull_request").is_none());
    assert_eq!(
        plain["assets"][0]["browser_download_url"],
        "/repos/api/v1/attachments/0a-1b"
    );
    issue.set_is_pull(true);
    issue.set_closed(true);
    let pull = IssueViews::issue("/repos", &repo, &issue, &[]);
    assert_eq!(pull["html_url"], "/repos/matus/garden/pulls/7");
    assert_eq!(pull["state"], "closed");
    assert_eq!(pull["pull_request"]["head"], "beans");
}
