use super::Blank;

#[test]
fn only_an_untouched_disk_is_blank() {
    assert!(Blank::is(&[0; 64]));
    assert!(Blank::is(&[0xff; 64]));
    let mut table = [0; 512];
    table[510] = 0x55;
    assert!(!Blank::is(&table));
    // Erased flash with zeros between it is a disk in use.
    assert!(!Blank::is(&[0xff, 0]));
}

#[test]
fn the_tail_of_a_small_disk_is_all_of_it() {
    assert_eq!(Blank::tail(1024), 0);
    assert_eq!(Blank::tail(17 * 1024 * 1024), 1024 * 1024);
}
