//! A call's tracks, with a number as a line's name.

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use super::*;
use crate::tap::Kind;

/// An offer that keeps what was written into it. New lines count from 10.
#[derive(Default)]
struct Offer {
    added: Vec<(Kind, String)>,
    stopped: Vec<u32>,
    made: u32,
}

impl Lines<u32> for Offer {
    fn add(&mut self, kind: Kind, stream: String) -> u32 {
        self.added.push((kind, stream));
        self.made += 1;
        9 + self.made
    }

    fn stop(&mut self, line: u32) {
        self.stopped.push(line);
    }
}

impl Offer {
    /// What `heard` offers its page next.
    fn of(heard: &mut Heard<u32>) -> Self {
        let mut offer = Offer::default();
        heard.offer(&mut offer);
        offer
    }

    fn is_empty(&self) -> bool {
        self.added.is_empty() && self.stopped.is_empty()
    }

    fn streams(&self) -> Vec<&str> {
        self.added.iter().map(|(_, name)| name.as_str()).collect()
    }
}

/// Member 7 with a microphone, a camera and a screen on lines 0, 1 and 2.
struct Seven;

impl Seven {
    fn sends() -> Sent<u32> {
        let mut sent = Sent::default();
        for (line, kind) in [(0, Kind::Audio), (1, Kind::Video), (2, Kind::Video)] {
            let _ = sent.open(7, line, kind);
        }
        sent
    }

    fn heard_by(audio_only: bool, sent: &Sent<u32>) -> Heard<u32> {
        let mut heard = Heard::new(audio_only);
        sent.shared().for_each(|track| heard.open(track));
        heard
    }
}

#[test]
fn the_second_video_line_is_the_screen() {
    let sent = Seven::sends();
    let screens: Vec<bool> = sent
        .shared()
        .map(|track| track.upgrade().unwrap().screen())
        .collect();
    assert_eq!(screens, [false, false, true]);
    assert_eq!(sent.kind(0), Kind::Audio);
    assert_eq!(sent.kind(2), Kind::Video);
    assert_eq!(sent.kind(9), Kind::Audio);
}

#[test]
fn every_track_is_offered_once_under_its_senders_name() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(false, &sent);
    let offer = Offer::of(&mut heard);
    let wanted = [
        (Kind::Audio, "p7".to_string()),
        (Kind::Video, "p7".to_string()),
        (Kind::Video, "p7-screen".to_string()),
    ];
    assert_eq!(offer.added, wanted);
    assert!(Offer::of(&mut heard).is_empty());
}

#[test]
fn an_agent_is_offered_no_video() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(true, &sent);
    assert_eq!(Offer::of(&mut heard).added, [(Kind::Audio, "p7".into())]);
}

#[test]
fn media_waits_for_the_pages_answer() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(false, &sent);
    assert_eq!(heard.line_for(7, 1), None);
    Offer::of(&mut heard);
    assert_eq!(heard.line_for(7, 1), None);
    heard.answered();
    assert_eq!(heard.line_for(7, 1), Some(11));
    assert_eq!(heard.line_for(7, 5), None);
    assert_eq!(heard.line_for(8, 1), None);
}

#[test]
fn a_keyframe_is_asked_of_the_tracks_sender() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(false, &sent);
    Offer::of(&mut heard);
    assert_eq!(heard.source_of(12), Some((7, 2)));
    heard.answered();
    assert_eq!(heard.source_of(12), Some((7, 2)));
    assert_eq!(heard.source_of(2), None);
    drop(sent);
    assert_eq!(heard.source_of(12), None);
}

#[test]
fn a_track_that_is_gone_gives_its_line_back() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(true, &sent);
    Offer::of(&mut heard);
    heard.answered();
    drop(sent);
    assert_eq!(heard.line_for(7, 0), None);
    let offer = Offer::of(&mut heard);
    assert_eq!(offer.streams(), [""; 0]);
    assert_eq!(offer.stopped, [10]);
    assert!(Offer::of(&mut heard).is_empty());
    heard.answered();
    assert!(Offer::of(&mut heard).is_empty());
}

#[test]
fn a_track_gone_before_the_answer_is_stopped_after_it() {
    let sent = Seven::sends();
    let mut heard = Seven::heard_by(true, &sent);
    Offer::of(&mut heard);
    drop(sent);
    assert!(Offer::of(&mut heard).is_empty());
    heard.answered();
    assert_eq!(Offer::of(&mut heard).stopped, vec![10]);
}

#[test]
fn someone_who_joins_later_is_offered_next_to_the_rest() {
    let (seven, mut eight) = (Seven::sends(), Sent::default());
    let mut heard = Seven::heard_by(true, &seven);
    Offer::of(&mut heard);
    heard.answered();
    heard.open(eight.open(8, 0, Kind::Audio));
    assert_eq!(Offer::of(&mut heard).streams(), ["p8"]);
    heard.answered();
    assert!(heard.line_for(7, 0).is_some() && heard.line_for(8, 0).is_some());
}
