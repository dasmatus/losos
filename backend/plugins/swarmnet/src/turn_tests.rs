use super::Turn;
use alloc::vec::Vec;
use core::net::IpAddr;

fn boxes(count: u8) -> Vec<IpAddr> {
    (1..=count)
        .map(|host| IpAddr::from([192, 168, 1, host]))
        .collect()
}

#[test]
fn the_first_pass_starts_at_the_first_box() {
    assert_eq!(Turn::after(None, &boxes(3)).0, boxes(3));
}

#[test]
fn boxes_that_never_answer_do_not_keep_the_last_one_waiting() {
    let all = boxes(9);
    let healthy = all[8];
    let mut failed = None;
    for _ in 0..8 {
        let asked = Turn::after(failed, &all).0[0];
        assert_ne!(asked, healthy);
        failed = Some(asked);
    }
    assert_eq!(Turn::after(failed, &all).0[0], healthy);
    assert_eq!(Turn::after(Some(healthy), &all).0, all);
}

#[test]
fn a_box_that_left_keeps_its_place_in_the_order() {
    let all = boxes(4);
    let left = [all[0], all[2], all[3]];
    assert_eq!(Turn::after(Some(all[1]), &left).0, [all[2], all[3], all[0]]);
    assert_eq!(Turn::after(Some(all[1]), &[]).0, boxes(0));
}
