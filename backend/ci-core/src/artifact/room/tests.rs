use super::{Limit, Room};

#[test]
fn artifacts_fit_until_the_archive_is_full() {
    let limit = Limit::Bytes.get() as u64;
    let mut room = Room::beside(1000);
    assert!(room.fits(limit - 1024 - 1000));
    assert!(!room.fits(limit - 1024 - 999));
    assert!(!room.fits(u64::MAX));
    room.take(5000);
    assert!(room.fits(limit - 2 * 1024 - 6000));
    assert!(!room.fits(limit - 2 * 1024 - 5999));
    assert!(!Room::beside(Limit::Bytes.get()).fits(0));
    assert_eq!(Room::path("site"), ".losos-artifacts/site.tar.gz");
}
