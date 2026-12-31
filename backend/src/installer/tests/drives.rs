use super::*;

#[test]
fn the_disks_a_countdown_names_are_the_ones_the_plan_erases() {
    let mut opts = opts();
    let seen = opts
        .settle_among(vec![disk("sda", 64_000_000_000, Vec::new())])
        .unwrap();
    assert_eq!(seen, ["/dev/sda"]);
    assert_eq!(opts.drives_label(), "/dev/sda");
    // A second disk plugged in during the countdown stays out of it.
    let later = [
        disk("sda", 64_000_000_000, Vec::new()),
        disk("sdb", 64_000_000_000, Vec::new()),
    ];
    let plan = plan_install(&opts, &later).unwrap();
    assert!(plan.0.contains(&Step::Note(Note::Drives(seen))));
}

#[test]
fn with_no_disk_to_name_nothing_is_settled() {
    let mut opts = opts();
    assert!(opts.settle_among(Vec::new()).is_err());
    assert_eq!(opts.drives_label(), "picked by the installer");
}
