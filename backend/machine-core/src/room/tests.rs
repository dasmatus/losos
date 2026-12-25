use super::Room;

#[test]
fn a_box_keeps_its_spare_room() {
    let room = Room {
        whole: 100,
        spare: 10,
    };
    assert_eq!((room.ahead(30), room.ahead(101)), (70, 0));
    assert!(room.fits(70, 80) && !room.fits(70, 79));
    assert!(room.fits(0, 10) && !room.fits(0, 9));
    assert!(!room.fits(u64::MAX, u64::MAX - 1));
}
