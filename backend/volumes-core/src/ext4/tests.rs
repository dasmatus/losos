use alloc::vec;

use super::Ext4;

#[test]
fn only_an_empty_volume_is_ever_formatted() {
    assert!(!Ext4::is_on(&[]).expect("empty"));
    let mut block = vec![0; 4096];
    block[7] = 1;
    assert!(Ext4::is_on(&block).is_err(), "someone's data");
    block[1080] = 0x53;
    block[1081] = 0xef;
    assert!(Ext4::is_on(&block).expect("ext4"));
}
