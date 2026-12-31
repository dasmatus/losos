use std::net::{Ipv4Addr, UdpSocket};
use std::os::unix::fs::FileExt as _;

use losos_gateway_core::installs::{Discover, Lease};

use super::image::OwnImage;
use super::lease::Reply;
use super::{Disks, ImageOffer, LeaseAt};
use crate::mesh_sign::MeshKey;

#[test]
fn a_disk_is_blank_until_either_end_holds_something() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("disk");
    let disk = std::fs::File::create(&path).unwrap();
    let size = 64 * 1024 * 1024;
    disk.set_len(size).unwrap();
    assert!(Disks::is_blank(&path).unwrap());
    for at in [510, size - 1] {
        disk.write_at(&[0x55], at).unwrap();
        assert!(!Disks::is_blank(&path).unwrap(), "{at}");
        disk.write_at(&[0], at).unwrap();
    }
    assert!(Disks::is_blank(&path).unwrap());
}

#[test]
fn the_edges_answers_are_told_apart() {
    let lease = r#"{"overrides":"{ ... }: { }","seal":"s","key":"k"}"#;
    let settings = Reply::read(&format!("{lease}\n200"));
    assert!(matches!(settings, Reply::Settings(_)), "{settings:?}");
    assert_eq!(Reply::read("{\"error\":\"accept it\"}\n202"), Reply::Wait);
    assert_eq!(Reply::read("\n403"), Reply::OwnDisk);
    assert_eq!(Reply::read("\n404"), Reply::OwnDisk);
    assert!(matches!(Reply::read("\n502"), Reply::Again(_)));
    assert!(matches!(Reply::read("hello\n200"), Reply::Again(_)));
}

fn lease(text: &str) -> Lease {
    let key = MeshKey::from_hex(&"7".repeat(64)).unwrap();
    Lease::build()
        .overrides(text.to_string())
        .seal(key.seal(text, "attic", 1_790_000_000))
        .key(key.public())
        .done()
}

#[test]
fn settings_are_staged_only_with_a_good_signature() {
    let dir = tempfile::tempdir().unwrap();
    let stage = dir.path().join("stage");
    let text = "{ ... }:\n\n{\n  losos.sharingLocally = true;\n}\n";
    let good = lease(text);
    LeaseAt::stage(&good, &[], &stage).unwrap();
    let laid = std::fs::read_to_string(stage.join("overrides.nix")).unwrap();
    assert_eq!(laid, text);

    let forged = Lease::build()
        .overrides(text.replace("true", "false"))
        .seal(good.seal().clone())
        .key(good.key().clone())
        .done();
    assert!(LeaseAt::stage(&forged, &[], &stage).is_err());
    let other = ["ed25519:somebody-else".to_string()];
    assert!(LeaseAt::stage(&good, &other, &stage).is_err());
    assert!(LeaseAt::stage(&lease("not a settings file"), &[], &stage).is_err());
}

#[test]
fn only_a_whole_discover_is_heard() {
    let ours = UdpSocket::bind("127.0.0.1:0").unwrap();
    let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
    let to = ours.local_addr().unwrap();
    assert!(!ImageOffer::heard(&ours).unwrap());
    sender.send_to(b"hello", to).unwrap();
    assert!(!ImageOffer::heard(&ours).unwrap());
    sender.send_to(b"hello", to).unwrap();
    sender.send_to(Discover::packet(), to).unwrap();
    assert!(ImageOffer::heard(&ours).unwrap());
    assert!(!ImageOffer::heard(&ours).unwrap(), "every packet was taken");
}

#[test]
fn an_edge_elsewhere_gets_no_settings() {
    assert!(ImageOffer::own_address("https://8.8.8.8").is_err());
    assert!(ImageOffer::own_address("nonsense").is_err());
}

#[test]
fn an_image_is_offered_under_its_folders_name() {
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().join("abc-losos-netboot");
    std::fs::create_dir(&at).unwrap();
    let address = Ipv4Addr::new(192, 168, 1, 20);
    assert!(OwnImage::read(&at, address).is_none());
    std::fs::write(at.join("cmdline"), "init=/nix/store/abc/init quiet\n").unwrap();
    let image = OwnImage::read(&at, address).unwrap();
    assert_eq!(image.id(), "abc-losos-netboot");
    assert_eq!(image.cmdline(), "init=/nix/store/abc/init quiet");
}
