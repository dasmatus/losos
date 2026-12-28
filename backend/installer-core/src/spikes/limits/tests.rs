use super::{Limits, Threshold};
use alloc::borrow::ToOwned;

#[test]
fn a_setting_that_is_a_number_replaces_its_default() {
    let limits = Limits::from_settings(|name| match name {
        "LOSOS_SPIKE_MEMORY_PERCENT" => Some("40".to_owned()),
        "LOSOS_SPIKE_CPU_SECS" => Some("soon".to_owned()),
        _ => None,
    });
    let memory = Threshold {
        percent: 40,
        secs: 3,
    };
    let processor = Threshold {
        percent: 95,
        secs: 60,
    };
    assert_eq!(limits, Limits { memory, processor });
}
