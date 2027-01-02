use super::{Phase, Trouble};
use crate::import::Site;
use crate::outside::Answer;
use alloc::vec::Vec;

#[test]
fn github_says_what_is_wrong() {
    for (status, body, trouble) in [
        (200, "", None),
        (401, "", Some(Trouble::Token)),
        (403, "API rate limit exceeded", Some(Trouble::Limit)),
        (403, "Resource not accessible", Some(Trouble::Token)),
        (404, "", Some(Trouble::Missing)),
        (406, "", Some(Trouble::Missing)),
        (0, "", Some(Trouble::Network)),
        (502, "", Some(Trouble::Network)),
    ] {
        let answer = Answer::of(status, body.into());
        assert_eq!(Trouble::of(Site::Github, &answer), trouble, "{status}");
    }
}

#[test]
fn gitlab_is_asked_again_a_minute_later() {
    let busy = Answer::of(429, Vec::new());
    assert_eq!(Trouble::of(Site::Forgejo, &busy), Some(Trouble::Limit));
    let trouble = Trouble::of(Site::Gitlab, &busy).unwrap();
    assert_eq!((trouble.wait(1), trouble.wait(4)), (Some(60), None));
    assert_eq!(trouble.as_str(), "limit");
}

#[test]
fn the_words_are_read_back() {
    for phase in Phase::all() {
        assert_eq!(Phase::parse(phase.as_str()), Some(phase));
    }
    assert_eq!(Trouble::parse("limit"), Trouble::Limit);
    assert_eq!(Trouble::parse("odd"), Trouble::Box);
}

#[test]
fn only_a_silent_github_is_asked_again_and_not_for_ever() {
    let waits: Vec<_> = (1..=4).map(|times| Trouble::Network.wait(times)).collect();
    assert_eq!(waits, [Some(5), Some(30), Some(120), None]);
    for trouble in [
        Trouble::Missing,
        Trouble::Token,
        Trouble::Limit,
        Trouble::Box,
    ] {
        assert_eq!(trouble.wait(1), None, "{trouble:?}");
    }
}
