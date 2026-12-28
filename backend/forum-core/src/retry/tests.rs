use super::*;

#[test]
fn waits_double_up_to_half_a_day_and_end() {
    assert_eq!(Retry::wait(-1), Some(60));
    assert_eq!(Retry::wait(0), Some(60));
    assert_eq!(Retry::wait(1), Some(120));
    assert_eq!(Retry::wait(9), Some(30_720));
    assert_eq!(Retry::wait(10), Some(43_200));
    assert_eq!(Retry::wait(11), Some(43_200));
    assert_eq!(Retry::wait(12), None);
}
