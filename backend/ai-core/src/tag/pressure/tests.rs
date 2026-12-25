use super::*;

#[test]
fn less_than_a_tenth_available_is_pressure() {
    let raw = "MemTotal:       4000000 kB\nMemFree: 1 kB\nMemAvailable:    399999 kB\n";
    assert!(Pressure::in_meminfo(raw));
    assert!(!Pressure::in_meminfo(&raw.replace("399999", "400000")));
    for unknown in ["", "MemTotal: 4 kB", "MemTotal: 0 kB\nMemAvailable: 0 kB"] {
        assert!(!Pressure::in_meminfo(unknown), "{unknown}");
    }
}

#[test]
fn the_sweep_says_why() {
    let idle = Sweep::Idle.time();
    assert_eq!(
        Sweep::threshold(idle, true),
        (Sweep::Every.time(), SweepReason::MemoryPressure)
    );
    assert_eq!(
        Sweep::threshold(idle, false),
        (Sweep::Idle.time(), SweepReason::InactivityThreshold)
    );
    // The compressed sweep is capped at the pressure floor, never 0.
    let (low, _) = Sweep::threshold(Duration::from_secs(10), true);
    assert_eq!(low, Sweep::Floor.time());
}
