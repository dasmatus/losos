use super::*;
use crate::gateway::pe::tests::tiny_pe;

#[test]
fn what_is_not_an_image_has_no_pcr_11() {
    let mut pe = alloc::vec![0u8; 0x200];
    pe[..2].copy_from_slice(b"MZ");
    assert!(UnifiedKernel(&pe).pcr11().is_err());
}

#[test]
fn a_section_is_measured_as_its_name_and_then_its_contents() {
    let expected = Pcr::default()
        .extend(&Sha256::digest(b".linux\0"))
        .extend(&Sha256::digest(b"kernel"));
    assert_eq!(
        UnifiedKernel(&tiny_pe(b"kernel")).pcr11(),
        Ok(expected.value())
    );
}

/// Compared with `systemd-measure calculate` on a ukify-built image by
/// the swtpm vector script; set `GW_UKI` and `GW_PCR11` to rerun.
#[test]
#[ignore = "needs a unified kernel image and systemd-measure's answer"]
fn matches_systemd_measure() {
    let uki = std::fs::read(std::env::var("GW_UKI").unwrap()).unwrap();
    let expected = std::env::var("GW_PCR11").unwrap();
    assert_eq!(
        hex::encode(UnifiedKernel(&uki).pcr11().unwrap()),
        expected.to_lowercase()
    );
}
