use super::*;

#[test]
fn grow_reports_no_growth_rather_than_claiming_success() {
    // The failure this guards is real: resize2fs against a mapping that was
    // never resized prints "Nothing to do!" and exits 0. A command that
    // reported the exit status would call that a success.
    let mut inert = FakeLosos::new();
    inert.set_grow_effect(crate::fake::GrowEffect::Inert);
    let out = cmd_grow(&mut inert).unwrap();
    assert_eq!(out["grew"], false, "a no-op grow must not report success");
    assert_eq!(out["beforeBytes"], out["afterBytes"]);
}
