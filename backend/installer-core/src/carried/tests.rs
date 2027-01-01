use super::Carried;
use crate::target_file::Firmware;
use alloc::string::ToString;

fn carried() -> Carried {
    Carried::new("/nix/store/x-systems".to_string())
}

#[test]
fn a_system_is_picked_by_firmware_and_chip() {
    assert_eq!(
        carried().system(Firmware::Uefi, true),
        "/nix/store/x-systems/uefi-tpm"
    );
    assert_eq!(
        carried().system(Firmware::Bios, false),
        "/nix/store/x-systems/bios-keyfile"
    );
}

#[test]
fn a_layout_is_picked_by_the_number_of_disks() {
    assert_eq!(
        carried().layout(Firmware::Uefi, 2).unwrap(),
        "/nix/store/x-systems/layouts/uefi-2"
    );
    assert!(carried().layout(Firmware::Uefi, 8).is_ok());
    for none in [0, 9] {
        let refused = carried().layout(Firmware::Bios, none).unwrap_err();
        assert!(refused.contains("1 to 8 disks"), "{refused}");
    }
}

#[test]
fn every_drive_gets_the_layouts_name_in_order() {
    let links = Carried::links(&["/dev/sdb".to_string(), "/dev/sda".to_string()]);
    assert_eq!(
        links,
        [
            (
                "/dev/losos-install/drive0".to_string(),
                "/dev/sdb".to_string()
            ),
            (
                "/dev/losos-install/drive1".to_string(),
                "/dev/sda".to_string()
            ),
        ]
    );
}
