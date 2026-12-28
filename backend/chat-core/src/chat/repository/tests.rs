use super::super::scripted::Scripted;
use super::{json, RepoRoom};

#[test]
fn a_private_repository_s_room_is_by_invitation() {
    let hs = Scripted::always(json!({ "room_id": "!r:mattbox.local" }));
    let repo = RepoRoom {
        name: "site".into(),
        url: "https://mattbox.local/repos/eva/site".into(),
        public: false,
    };
    let room = hs.service().repo_room("@eva:b", "@losos-repos:b", &repo);
    assert_eq!(room.unwrap(), "!r:mattbox.local");
    let wanted = repo.wanted("@losos-repos:b");
    assert_eq!(wanted["preset"], "private_chat");
    assert_eq!(
        wanted["topic"],
        "LosOS Repos: https://mattbox.local/repos/eva/site"
    );
    assert_eq!(
        *hs.last().path(),
        "/_matrix/client/v3/rooms/%21r%3Amattbox.local/join?user_id=%40losos-repos%3Ab"
    );
}
