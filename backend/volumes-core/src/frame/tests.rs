use alloc::string::ToString as _;

use super::Frame;
use crate::message::{Message, Reply};

#[test]
fn an_answer_comes_back_as_it_was_or_as_its_reason() {
    let sent = Message::from(Reply::Missing);
    let frame = Frame::answer(sent.encode());
    assert_eq!(Frame::read_answer(&frame).expect("a reply"), sent);
    let refused = Frame::answer(Err(anyhow::anyhow!("beta is out of reach")));
    let why = Frame::read_answer(&refused).expect_err("a reason");
    assert_eq!(why.to_string(), "beta is out of reach");
    assert!(Frame::read_answer(&[]).is_err());
}

#[test]
fn a_frame_past_the_limit_is_refused_before_it_is_read() {
    let most = 32 * 1024 * 1024_u32;
    assert_eq!(
        Frame::follows(most.to_le_bytes()).expect("fits"),
        33_554_432
    );
    assert!(Frame::follows((most + 1).to_le_bytes()).is_err());
    assert_eq!(Frame::length(&[7; 258]).expect("fits"), [2, 1, 0, 0]);
}
