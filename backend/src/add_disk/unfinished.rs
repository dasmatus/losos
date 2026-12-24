//! An add that stopped between its two commands: `pvcreate` labelled the
//! disk and `vgextend` failed. The disk is in no group, so it holds nothing,
//! and the next add takes it up at `vgextend`. An LVM disk of any group,
//! known here or not, stays refused.

use super::System;

impl System {
    /// A box whose own disks are still to be filled in, with the physical
    /// volumes that no group uses. `pv_in_use` is set on a disk whose own
    /// group is missing here. `run` runs a program and hands back its output.
    pub(crate) fn probed(
        run: impl FnOnce(&str, &[&str]) -> anyhow::Result<String>,
    ) -> anyhow::Result<Self> {
        let free = "vg_name=\"\" && pv_in_use=0";
        let found = run("pvs", &["--noheadings", "-o", "pv_name", "--select", free])?;
        Ok(System {
            unused: found.split_whitespace().map(str::to_string).collect(),
            ..System::default()
        })
    }

    /// Whether `signature` on the disk is only what an unfinished add left.
    pub(super) fn unfinished(&self, path: &str, signature: &str) -> bool {
        signature == "LVM2_member" && self.unused.iter().any(|pv| pv == path)
    }

    /// The commands, in order, as argv. No `--yes`: if pvcreate finds
    /// anything after all, it asks, finds no terminal, and refuses.
    pub(crate) fn plan(&self, path: &str) -> Vec<Vec<String>> {
        let label = vec!["pvcreate".into(), path.into()];
        let join = vec!["vgextend".into(), crate::grow::VG.into(), path.into()];
        if self.unused.iter().any(|pv| pv == path) {
            vec![join]
        } else {
            vec![label, join]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{assess, Probe, Refusal};
    use super::*;
    use crate::fake::FakeLosos;
    use crate::losos::cmd_add_disk;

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
    fn a_labelled_disk_in_no_group_is_offered_and_only_joined() {
        let system = Disk::system(&["/dev/sdb"]);
        let found = ["LVM2_member".to_string()];
        assert_eq!(assess(&Disk::labelled(), &found, &system), None);
        assert_eq!(
            system.plan("/dev/sdb"),
            vec![vec!["vgextend", "persist-vg", "/dev/sdb"]]
        );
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

    #[test]
    fn an_lvm_disk_of_some_group_stays_refused() {
        let system = Disk::system(&["/dev/sdc"]);
        let refusal = assess(&Disk::labelled(), &[], &system);
        assert!(matches!(refusal, Some(Refusal::Signature { .. })));
        assert_eq!(system.plan("/dev/sdb").len(), 2);
    }

    #[test]
    fn any_other_signature_beside_the_label_still_refuses() {
        let system = Disk::system(&["/dev/sdb"]);
        let found = ["LVM2_member".to_string(), "ext4".to_string()];
        assert_eq!(
            assess(&Disk::labelled(), &found, &system),
            Some(Refusal::Signature {
                found: "ext4".into()
            })
        );
    }
}
