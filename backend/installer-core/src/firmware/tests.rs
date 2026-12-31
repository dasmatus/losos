use super::Firmware::{self, Bios, Uefi};

#[test]
fn the_firmware_that_booted_the_medium_decides_by_itself() {
    for booted in [Bios, Uefi] {
        for preset in [None, Some(""), Some("auto")] {
            assert_eq!(Firmware::decide(None, preset, booted).unwrap().0, booted);
        }
    }
}

#[test]
fn a_flag_outranks_the_preset_and_the_preset_the_boot() {
    let decide = |flag, preset| Firmware::decide(flag, preset, Uefi).unwrap().0;
    assert_eq!(decide(None, Some("bios")), Bios);
    assert_eq!(decide(Some(Uefi), Some("bios")), Uefi);
    assert_eq!(decide(Some(Bios), Some("uefi")), Bios);
}

#[test]
fn uefi_is_refused_on_a_medium_booted_in_bios_mode() {
    assert!(Firmware::decide(Some(Uefi), None, Bios).is_err());
    assert!(Firmware::decide(None, Some("uefi"), Bios).is_err());
    assert!(Firmware::decide(Some(Bios), Some("uefi"), Bios).is_ok());
}

#[test]
fn a_typo_in_the_preset_is_refused() {
    let error = Firmware::decide(None, Some("efi"), Uefi).unwrap_err();
    assert!(error.contains("LOSOS_FIRMWARE=efi"));
}

#[test]
fn the_log_names_the_firmware_and_the_reason() {
    let (firmware, why) = Firmware::decide(None, None, Bios).unwrap();
    assert_eq!(
        firmware.log_line(why),
        "losos-install: firmware: BIOS (the firmware that started this medium)"
    );
}
