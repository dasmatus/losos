use super::super::*;
use alloc::string::ToString;

fn copy<'a>(text: &'a str, sha: &'a str, at: i64) -> SignedCopy<'a> {
    SignedCopy::build().text(text).sha(sha).at(at).done()
}

fn mark(sha: &str, text: &str) -> Mark {
    Mark::build()
        .sha(sha.to_string())
        .text(text.to_string())
        .pushed_at(None)
        .at(None)
        .done()
}

#[test]
fn no_mark_yields_to_the_mirror() {
    // Provisioned boxes start with the mesh's text as their own.
    assert_eq!(
        MeshPlan::decide("mesh's text", Some(copy("mesh's text", "h1", 10)), None),
        MeshPlan::Nothing
    );
    assert_eq!(
        MeshPlan::decide("this box's text", Some(copy("mesh's text", "h1", 10)), None),
        MeshPlan::Take
    );
    // A brand-new mirror has nothing to take; this box seeds it.
    assert_eq!(MeshPlan::decide("anything", None, None), MeshPlan::Push);
}

#[test]
fn only_one_side_moving_creates_no_conflict() {
    let m = mark("h1", "the shared text");
    // Same on both sides.
    assert_eq!(
        MeshPlan::decide(
            "the shared text",
            Some(copy("the shared text", "h1", 5)),
            Some(&m)
        ),
        MeshPlan::Nothing
    );
    // The mirror moved; the box did not. Take it.
    assert_eq!(
        MeshPlan::decide(
            "the shared text",
            Some(copy("newer text", "h2", 9)),
            Some(&m)
        ),
        MeshPlan::Take
    );
    // The box moved; the mirror did not. Push.
    assert_eq!(
        MeshPlan::decide(
            "a newer edit",
            Some(copy("the shared text", "h1", 5)),
            Some(&m)
        ),
        MeshPlan::Push
    );
    // A mirror with no branch gets seeded, even with a mark.
    assert_eq!(
        MeshPlan::decide("a newer edit", None, Some(&m)),
        MeshPlan::Push
    );
}

#[test]
fn both_moving_resolves_by_the_last_writer() {
    // The box pushed at 10; the mirror's head says 7 is a take at h2.
    let m = mark("h1", "the shared text").with_pushed_at(Some(10));
    assert_eq!(
        MeshPlan::decide(
            "box's text",
            Some(copy("older mesh text", "h2", 7)),
            Some(&m)
        ),
        MeshPlan::Push
    );
    // The mirror head is newer: it wins.
    assert_eq!(
        MeshPlan::decide(
            "box's text",
            Some(copy("newer mesh text", "h2", 11)),
            Some(&m)
        ),
        MeshPlan::Take
    );
    // Same instant: a counted push of the box's own wins the tie, since
    // the mirror head already agrees with *something* of this box's.
    assert_eq!(
        MeshPlan::decide("box's text", Some(copy("mesh text", "h2", 10)), Some(&m)),
        MeshPlan::Push
    );
    // A box that has never pushed loses to any mirror movement, however
    // old: there is no moment of its own to win with.
    let unpushed = mark("h1", "the shared text");
    assert_eq!(
        MeshPlan::decide(
            "box's text",
            Some(copy("mesh text", "h2", 1)),
            Some(&unpushed)
        ),
        MeshPlan::Take
    );
}
