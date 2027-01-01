use super::super::{Countdown, Ending, Offer, Row};
use super::Product;
use alloc::vec;
use core::time::Duration;

#[test]
fn the_gateways_screens_name_the_gateway() {
    let countdown = Countdown::new(vec!["/dev/sda".into()]).with_product(Product::Gateway);
    assert_eq!(
        countdown.rows(Duration::from_secs(4))[0],
        Row::Head("The LosOS edge gateway installs in 4 s".into())
    );
    let done = Ending::finished(Product::Gateway, true, true, &[], &Offer::None);
    assert_eq!(
        done[0],
        Row::Head("The LosOS edge gateway is installed".into())
    );
    assert!(done.contains(&Row::Muted(
        "The gateway shows its address and key on this screen once it is up.".into()
    )));
}

#[test]
fn a_medium_without_a_system_of_its_own_installs_a_box() {
    assert_eq!(Product::default().name(), "LosOS");
}
