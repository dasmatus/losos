use super::Refusal;
use alloc::string::ToString;

#[test]
fn every_refusal_says_what_stops_the_install() {
    for (refusal, words) in [
        (Refusal::NoAddress, "losos-ctl install"),
        (Refusal::Unreachable("timed out"), "(timed out)"),
        (Refusal::BadSeal("unsigned"), "not used: unsigned"),
        (Refusal::FailsApply("line 3"), "Apply gate (line 3)"),
    ] {
        assert!(refusal.to_string().contains(words), "{refusal}");
    }
}
