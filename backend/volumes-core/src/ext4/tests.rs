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

#[test]
fn a_volume_that_does_not_open_is_never_formatted() {
    let mut block = vec![0; 4096];
    assert!(!Ext4::is_in(&block).expect("cut short"));
    block[9] = 7;
    assert!(Ext4::is_in(&block).is_err(), "another key");
    block[1080..1082].copy_from_slice(&[0x53, 0xef]);
    assert!(Ext4::is_in(&block).expect("ext4"));
}
