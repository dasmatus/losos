use alloc::vec;
use alloc::vec::Vec;

use crate::block::{Block, Version};
use crate::message::{Message, Request};

#[test]
fn a_message_comes_back_whole_or_not_at_all() {
    let sent = Message::new(
        Request::Find { name: "db".into() },
        vec![
            Block::new(3, Version::new(9), vec![7; 4096]),
            Block::new(4, Version::new(9), Vec::new()),
        ],
    );
    let bytes = sent.encode().expect("encode");
    assert_eq!(Message::decode(&bytes).expect("decode"), sent);
    for cut in [0, 3, 10, bytes.len() - 1] {
        assert!(Message::<Request>::decode(&bytes[..cut]).is_err(), "{cut}");
    }
}
