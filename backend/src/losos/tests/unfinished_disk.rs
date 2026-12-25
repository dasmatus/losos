use super::*;
use crate::add_disk::{Probe, System};

struct Disk;

impl Disk {
    fn labelled() -> Probe {
        Probe::default()
            .with_path("/dev/sdb".into())
            .with_kind("disk".into())
            .with_size(500 << 30)
            .with_fstype(Some("LVM2_member".into()))
    }

    fn system(unused: &[&str]) -> System {
        System::build()
            .disks(vec!["/dev/sda".into()])
            .transports(vec![None])
            .unused(unused.iter().map(ToString::to_string).collect())
            .done()
    }
}

#[test]
fn the_command_refuses_the_label_until_no_group_owns_it_then_joins_and_grows() {
    let mut fake = FakeLosos::new();
    fake.set_disks(vec![Disk::labelled()]);
    fake.set_system(Disk::system(&[]));
    assert!(cmd_add_disk(&mut fake, "/dev/sdb", "sdb").is_err());
    assert_eq!(fake.add_disk_ran().len(), 0);
    let answer = "  /dev/sdb  \n".to_string();
    fake.system_mut()
        .set_unused(System::probed(|_, _| Ok(answer)).unwrap().unused().clone());
    cmd_add_disk(&mut fake, "/dev/sdb", "sdb").unwrap();
    assert_eq!(fake.add_disk_ran().len(), 1, "no second pvcreate");
    assert_eq!(fake.add_disk_ran()[0][0], "vgextend");
    assert_eq!(fake.grow_ran().len(), 3, "the ordinary grow follows");
}
