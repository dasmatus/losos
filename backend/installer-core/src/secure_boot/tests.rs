use super::SecureBoot;

#[test]
fn secure_boot_state_is_read_from_the_variable_or_absent_under_bios() {
    // Four attribute bytes (NV+BS+RT), then the value.
    let on = [7, 0, 0, 0, 1];
    let off = [7, 0, 0, 0, 0];
    assert_eq!(
        SecureBoot::from_efivar(false, Some(&on)),
        SecureBoot::Enabled
    );
    assert_eq!(
        SecureBoot::from_efivar(false, Some(&off)),
        SecureBoot::Disabled
    );
    // No variable at all (firmware without Secure Boot support) is off.
    assert_eq!(SecureBoot::from_efivar(false, None), SecureBoot::Disabled);
    // A truncated variable never counts as enabled.
    assert_eq!(
        SecureBoot::from_efivar(false, Some(&[7, 0])),
        SecureBoot::Disabled
    );
    // Under BIOS the variable cannot exist and the answer is neither.
    assert_eq!(SecureBoot::from_efivar(true, Some(&on)), SecureBoot::Bios);
    assert!(SecureBoot::Enabled
        .banner()
        .starts_with("Secure Boot: enabled"));
    assert!(SecureBoot::Disabled
        .banner()
        .starts_with("Secure Boot: disabled"));
    assert!(SecureBoot::Bios.banner().contains("BIOS"));
}
