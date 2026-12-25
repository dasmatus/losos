use super::*;
use crate::add_disk::{Probe, System};

struct Disk;

impl Disk {
    fn labelled() -> Probe {
        Probe {
            path: "/dev/sdb".into(),
            kind: "disk".into(),
            size: 500 << 30,
            fstype: Some("LVM2_member".into()),
            ..Probe::default()
        }
    }

    fn system(unused: &[&str]) -> System {
        System {
            disks: vec!["/dev/sda".into()],
            transports: vec![None],
            unused: unused.iter().map(ToString::to_string).collect(),
        }
    }
}

#[test]
fn the_command_refuses_the_label_until_no_group_owns_it_then_joins_and_grows() {
    let mut fake = FakeLosos::new();
    fake.disks = vec![Disk::labelled()];
    fake.system = Disk::system(&[]);
    assert!(cmd_add_disk(&mut fake, "/dev/sdb", "sdb").is_err());
    assert_eq!(fake.add_disk_ran.len(), 0);
    let answer = "  /dev/sdb  \n".to_string();
    fake.system.unused = System::probed(|_, _| Ok(answer)).unwrap().unused;
    cmd_add_disk(&mut fake, "/dev/sdb", "sdb").unwrap();
    assert_eq!(fake.add_disk_ran.len(), 1, "no second pvcreate");
    assert_eq!(fake.add_disk_ran[0][0], "vgextend");
    assert_eq!(fake.grow_ran.len(), 3, "the ordinary grow follows");
}
