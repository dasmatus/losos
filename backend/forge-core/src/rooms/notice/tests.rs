use super::*;
use serde_json::json;

fn who(login: &str) -> String {
    RoomNames::address(login, "mattbox.local", "notshared", "@matus:mattbox.local")
}

#[test]
fn each_kind_of_event_reads_as_one_line_with_a_link() {
    let base = "https://mattbox.local";
    let pr = json!({
        "kind": "pull_request", "action": "opened", "owner": "notshared", "repo": "site",
        "number": 3, "title": "Hours <b>", "author": "eva@kitchenbox.local",
        "actor": "eva@kitchenbox.local", "chatRoom": "!r:mattbox.local",
    });
    let n = Wording::notice(&pr, base, &who).expect("a notice");
    assert_eq!(
            n.text,
            "@eva:kitchenbox.local opened pull request #3: Hours <b>\nhttps://mattbox.local/repos/notshared/site/pulls/3"
        );
    assert!(n.html.contains("Hours &lt;b&gt;"), "{}", n.html);
    assert!(n.html.contains("https://matrix.to/#/@eva:kitchenbox.local"));

    let push = json!({
        "kind": "push", "owner": "notshared", "repo": "site", "ref": "refs/heads/main",
        "before": "0", "after": "abcdef0123456789", "pusher": "notshared",
    });
    assert_eq!(
            Wording::notice(&push, base, &who).unwrap().text,
            "@matus:mattbox.local pushed to main: abcdef0\nhttps://mattbox.local/repos/notshared/site/commits"
        );

    let issue = json!({
        "kind": "issue", "action": "commented", "owner": "notshared", "repo": "site",
        "number": 7, "key": "LOS-7", "title": "Menu", "author": "eva@kitchenbox.local",
    });
    assert!(Wording::notice(&issue, base, &who)
        .unwrap()
        .text
        .starts_with("@eva:kitchenbox.local commented on issue LOS-7: Menu"));

    let status = json!({
        "kind": "status", "owner": "notshared", "repo": "site", "sha": "1234567890",
        "context": "build", "state": "failure", "description": "2 tests failed",
    });
    assert!(Wording::notice(&status, base, &who)
        .unwrap()
        .text
        .starts_with("build failed on 1234567: 2 tests failed"));
}

#[test]
fn what_nobody_reads_in_a_room_is_left_out() {
    let base = "https://mattbox.local";
    for event in [
        json!({ "kind": "status", "owner": "o", "repo": "r", "state": "pending" }),
        json!({ "kind": "pull_request", "owner": "o", "repo": "r", "number": 1, "action": "labeled" }),
        json!({ "kind": "push", "owner": "o", "repo": "r", "ref": "refs/notes/x" }),
        json!({ "kind": "push", "owner": "../o", "repo": "r", "ref": "refs/heads/x" }),
        json!({ "kind": "other", "owner": "o", "repo": "r" }),
    ] {
        assert_eq!(Wording::notice(&event, base, &who), None, "{event}");
    }
}
