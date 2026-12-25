//! A page hears its rings through its channel.

use super::{Page, RingMsg};
use losos_calls_core::rings::Page as _;
use tokio::sync::mpsc::unbounded_channel;

#[test]
fn a_page_hears_what_is_said_until_it_closes() {
    let (out, mut heard) = unbounded_channel();
    let page = Page(out);
    let nothing = || RingMsg::Rings { rings: Vec::new() };
    page.say(nothing());
    assert_eq!(heard.try_recv().unwrap(), nothing());
    assert!(!page.is_closed());
    drop(heard);
    assert!(page.is_closed());
    page.say(nothing());
}
