use super::super::super::test_box::state_at;
use super::*;
use std::ffi::OsStr;

#[test]
fn speedrun_is_asked_a_verb_and_nothing_from_the_request() {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_at(tmp.path());
    let dir = state.config().repo_path("matus", "notes");
    let cmd = SpeedrunCalls::serve(&state, Path::new("speedrun"), Verb::Receive, &dir);
    let args: Vec<&OsStr> = cmd.as_std().get_args().collect();
    let store = Stores::beside(&dir);
    let want: [&OsStr; 6] = [
        "serve".as_ref(),
        "receive".as_ref(),
        "--store".as_ref(),
        store.as_os_str(),
        "--git-dir".as_ref(),
        dir.as_os_str(),
    ];
    assert_eq!(args, want);
}
