use super::{Phase, Trouble};
use crate::outside::Answer;

#[test]
fn github_says_what_is_wrong() {
    for (status, body, trouble) in [
        (200, "", None),
        (401, "", Some(Trouble::Token)),
        (403, "API rate limit exceeded", Some(Trouble::Limit)),
        (403, "Resource not accessible", Some(Trouble::Token)),
        (404, "", Some(Trouble::Missing)),
        (0, "", Some(Trouble::Network)),
        (502, "", Some(Trouble::Network)),
    ] {
        let answer = Answer::of(status, body.into());
        assert_eq!(Trouble::of(&answer), trouble, "{status}");
    }
}

#[test]
fn the_words_are_read_back() {
    for phase in Phase::all() {
        assert_eq!(Phase::parse(phase.as_str()), Some(phase));
    }
    assert_eq!(Trouble::parse("limit"), Trouble::Limit);
    assert_eq!(Trouble::parse("odd"), Trouble::Box);
}
