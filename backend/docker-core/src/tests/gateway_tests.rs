//! An edge gateway's Swarm comes before the boxes' own ([`Gateway`]).

use crate::{Gateway, Offer, Step, Swarm};
use alloc::string::ToString as _;

#[test]
fn a_box_waits_for_the_first_look_and_no_longer() {
    assert_eq!(Gateway::read(None, 0), Gateway::Asking);
    assert_eq!(
        Gateway::read(None, Gateway::patience_secs()),
        Gateway::Nowhere
    );
    assert_eq!(Gateway::read(Some("here\n"), 0), Gateway::Here);
    assert_eq!(Gateway::read(Some("none\n"), 0), Gateway::Nowhere);
}

#[test]
fn a_box_starts_no_swarm_while_a_gateway_may_have_one() {
    let init = || Offer::plan("a", &Offer::default(), &Swarm::Alone, &[]);
    assert_eq!(init(), Step::Init);
    assert_eq!(Gateway::Asking.allow(init(), &Swarm::Alone), Step::Stay);
    assert_eq!(Gateway::Here.allow(init(), &Swarm::Alone), Step::Stay);
    assert_eq!(Gateway::Nowhere.allow(init(), &Swarm::Alone), Step::Init);
}

#[test]
fn an_offer_is_spoken_with_the_boxs_name() {
    let offer = Offer::default();
    let word = offer.word("kitchen").expect("text");
    assert_eq!(Offer::heard(&word), Some(("kitchen".to_string(), offer)));
    assert_eq!(Offer::heard("losos swarm join v1\n{}"), None);
    assert_eq!(Offer::heard(""), None);
}
