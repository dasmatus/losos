//! Adding a disk to the box's storage from Settings → Storage, without a
//! command line.
//!
//! The box keeps `/persist` on one logical volume in `persist-vg`
//! (`crate::grow`). A disk added later becomes one more physical volume in
//! that group, and then the ordinary grow claims it. The two commands that
//! do it, `pvcreate` and `vgextend`, destroy whatever is on the disk they are
//! given, and the box has no shell where someone could notice a wrong name.
//! So this module is mostly refusals: a disk is offered only when nothing on
//! it could be lost and nothing about it could stop the box from booting.
//!
//! A disk is **blank** when all of these hold:
//!
//! * it is a whole disk (`lsblk` type `disk`), writable and at least 1 GiB;
//! * it is fixed, not removable and not on USB: the volume group would span
//!   it, so a disk that goes missing leaves the box unable to open
//!   `/persist` at boot;
//! * it uses the same transport (SATA, `NVMe`, virtio, …) as a disk the box
//!   already boots from, so the initrd already carries its driver;
//! * it has no partitions, no partition table, no filesystem, RAID, LUKS or
//!   LVM signature (`wipefs --no-act`), and nothing on it is mounted;
//! * it is not one of the disks the system lives on.
//!
//! The pure half (parsing and [`assess`]) is here and tested; the IO half is
//! `io_backend.rs`, and the command layer re-probes right before it writes,
//! so a disk that changed between the list and the button is refused.

use serde::{Deserialize, Serialize};

/// A request to add a disk that is refused, in a sentence the owner can act
/// on. The HTTP layer answers it as a 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Invalid(pub String);

/// The smallest disk worth adding.
pub const MIN_BYTES: u64 = 1 << 30;

/// One block device as `lsblk --json --bytes --paths` reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Probe {
    #[serde(rename = "name")]
    pub path: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default, deserialize_with = "num")]
    pub size: u64,
    #[serde(default, deserialize_with = "flag")]
    pub rm: bool,
    #[serde(default, deserialize_with = "flag")]
    pub ro: bool,
    #[serde(default)]
    pub tran: Option<String>,
    #[serde(default)]
    pub fstype: Option<String>,
    #[serde(default)]
    pub pttype: Option<String>,
    #[serde(default)]
    pub mountpoints: Vec<Option<String>>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub serial: Option<String>,
    #[serde(default)]
    pub children: Vec<Probe>,
}

/// lsblk prints booleans as `true`/`false` in new versions and `"1"`/`"0"`
/// (or `1`/`0`) in older ones.
fn flag<'de, D: serde::Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Bool(b) => b,
        serde_json::Value::Number(n) => n.as_u64() == Some(1),
        serde_json::Value::String(s) => s == "1" || s == "true",
        _ => false,
    })
}

/// Sizes are numbers with `--bytes`, but some versions quote them.
fn num<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Number(n) => n.as_u64().unwrap_or(0),
        serde_json::Value::String(s) => s.parse().unwrap_or(0),
        _ => 0,
    })
}

#[derive(Deserialize)]
struct Lsblk {
    #[serde(default)]
    blockdevices: Vec<Probe>,
}

/// The arguments the IO half gives lsblk; [`parse_lsblk`] reads its answer.
pub const LSBLK_ARGS: &[&str] = &[
    "--json",
    "--bytes",
    "--paths",
    "--output",
    "NAME,TYPE,SIZE,RM,RO,TRAN,FSTYPE,PTTYPE,MOUNTPOINTS,MODEL,SERIAL",
];

pub(crate) fn parse_lsblk(json: &str) -> anyhow::Result<Vec<Probe>> {
    Ok(serde_json::from_str::<Lsblk>(json)?.blockdevices)
}

/// `wipefs --no-act --json <disk>`: the signature types it found. A disk
/// with none prints nothing at all, which is also an empty list.
pub(crate) fn parse_wipefs(json: &str) -> anyhow::Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Sig {
        #[serde(default)]
        r#type: Option<String>,
    }
    #[derive(Deserialize)]
    struct Out {
        #[serde(default)]
        signatures: Vec<Sig>,
    }
    if json.trim().is_empty() {
        return Ok(Vec::new());
    }
    let out: Out = serde_json::from_str(json)?;
    Ok(out
        .signatures
        .into_iter()
        .map(|s| s.r#type.unwrap_or_else(|| "unknown".to_string()))
        .collect())
}

/// What the box knows about its own disks, for [`assess`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct System {
    /// Whole disks the box lives on: the parents of `persist-vg`'s physical
    /// volumes and of `/boot`.
    pub disks: Vec<String>,
    /// Their transports, `None` for a disk lsblk names none for (virtio).
    pub transports: Vec<Option<String>>,
}

/// Why a disk is not offered. The owner reads [`Refusal::sentence`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum Refusal {
    NotADisk,
    ReadOnly,
    Removable,
    Usb,
    TooSmall,
    SystemDisk,
    Partitions,
    PartitionTable { table: String },
    Signature { found: String },
    Mounted { at: String },
    OtherTransport,
}

impl Refusal {
    pub(crate) fn sentence(&self) -> String {
        match self {
            Refusal::NotADisk => "This is not a whole disk.".into(),
            Refusal::ReadOnly => "This disk is read-only.".into(),
            Refusal::Removable => "This disk is removable. The box could not start without it once it holds your files.".into(),
            Refusal::Usb => "This disk is on USB. The box could not start without it once it holds your files.".into(),
            Refusal::TooSmall => "This disk is smaller than 1 GiB.".into(),
            Refusal::SystemDisk => "The box already runs from this disk.".into(),
            Refusal::Partitions => "This disk has partitions, so it may hold data.".into(),
            Refusal::PartitionTable { table } => format!("This disk has a partition table ({table}), so it may hold data."),
            Refusal::Signature { found } => format!("This disk holds {found} data. Only an empty disk can be added."),
            Refusal::Mounted { at } => format!("Something on this disk is in use at {at}."),
            Refusal::OtherTransport => "This disk is connected differently from the box's own disk, so the box might not find it while starting.".into(),
        }
    }
}

/// Whether `disk` may be added, given its signatures and the box's own
/// disks. `None` means blank. The order puts the sentence that best
/// explains the refusal first.
pub(crate) fn assess(disk: &Probe, signatures: &[String], system: &System) -> Option<Refusal> {
    if disk.kind != "disk" {
        return Some(Refusal::NotADisk);
    }
    if system.disks.iter().any(|d| d == &disk.path) {
        return Some(Refusal::SystemDisk);
    }
    if let Some(at) = mounted(disk) {
        return Some(Refusal::Mounted { at });
    }
    if !disk.children.is_empty() {
        return Some(Refusal::Partitions);
    }
    if let Some(table) = disk.pttype.as_deref().filter(|t| !t.is_empty()) {
        return Some(Refusal::PartitionTable {
            table: table.to_string(),
        });
    }
    if let Some(found) = disk.fstype.as_deref().filter(|t| !t.is_empty()) {
        return Some(Refusal::Signature {
            found: found.to_string(),
        });
    }
    if let Some(found) = signatures.first() {
        return Some(Refusal::Signature {
            found: found.clone(),
        });
    }
    if disk.ro {
        return Some(Refusal::ReadOnly);
    }
    if disk.tran.as_deref() == Some("usb") {
        return Some(Refusal::Usb);
    }
    if disk.rm {
        return Some(Refusal::Removable);
    }
    if disk.size < MIN_BYTES {
        return Some(Refusal::TooSmall);
    }
    if !system.transports.is_empty() && !system.transports.contains(&disk.tran) {
        return Some(Refusal::OtherTransport);
    }
    None
}

/// The first mount point on the disk or anything under it.
fn mounted(p: &Probe) -> Option<String> {
    p.mountpoints
        .iter()
        .flatten()
        .find(|m| !m.is_empty())
        .cloned()
        .or_else(|| p.children.iter().find_map(mounted))
}

/// A device path the box will pass to pvcreate: `/dev/` and a kernel name of
/// lower-case letters and digits, nothing else (no `..`, no `/dev/mapper`).
pub(crate) fn valid_path(path: &str) -> bool {
    path.strip_prefix("/dev/").is_some_and(|name| {
        !name.is_empty()
            && name.len() <= 32
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// The owner confirms by typing the disk's name, `sdb` for `/dev/sdb`.
/// Exact: no trimming of anything but surrounding spaces, no case folding.
pub(crate) fn confirmed(path: &str, typed: &str) -> bool {
    path.strip_prefix("/dev/")
        .is_some_and(|name| !name.is_empty() && typed.trim() == name)
}

/// The two commands, in order, as argv. No `--yes`: if pvcreate finds
/// anything after all, it asks, finds no terminal, and refuses.
pub(crate) fn plan(path: &str) -> Vec<Vec<String>> {
    vec![
        vec!["pvcreate".into(), path.into()],
        vec!["vgextend".into(), crate::grow::VG.into(), path.into()],
    ]
}

/// One row of `GET /api/storage/disks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub blank: bool,
    pub refusal: Option<Refusal>,
    pub reason: Option<String>,
}

impl Candidate {
    pub fn of(disk: &Probe, refusal: Option<Refusal>) -> Self {
        Candidate {
            path: disk.path.clone(),
            name: disk.path.trim_start_matches("/dev/").to_string(),
            size_bytes: disk.size,
            model: disk.model.as_ref().map(|m| m.trim().to_string()),
            serial: disk.serial.clone(),
            blank: refusal.is_none(),
            reason: refusal.as_ref().map(Refusal::sentence),
            refusal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(path: &str) -> Probe {
        Probe {
            path: path.into(),
            kind: "disk".into(),
            size: 500 << 30,
            tran: Some("sata".into()),
            ..Probe::default()
        }
    }

    fn system() -> System {
        System {
            disks: vec!["/dev/sda".into()],
            transports: vec![Some("sata".into())],
        }
    }

    #[test]
    fn a_blank_fixed_disk_of_the_same_kind_is_offered() {
        assert_eq!(assess(&disk("/dev/sdb"), &[], &system()), None);
    }

    #[test]
    fn the_system_disk_is_refused_even_when_it_looks_blank() {
        assert_eq!(
            assess(&disk("/dev/sda"), &[], &system()),
            Some(Refusal::SystemDisk)
        );
    }

    #[test]
    fn partitions_a_table_a_filesystem_and_any_signature_are_refused() {
        let mut d = disk("/dev/sdb");
        d.children = vec![Probe {
            path: "/dev/sdb1".into(),
            kind: "part".into(),
            ..Probe::default()
        }];
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::Partitions));

        let mut d = disk("/dev/sdb");
        d.pttype = Some("gpt".into());
        assert_eq!(
            assess(&d, &[], &system()),
            Some(Refusal::PartitionTable {
                table: "gpt".into()
            })
        );

        for fs in ["ext4", "LVM2_member", "crypto_LUKS", "linux_raid_member"] {
            let mut d = disk("/dev/sdb");
            d.fstype = Some(fs.into());
            assert_eq!(
                assess(&d, &[], &system()),
                Some(Refusal::Signature { found: fs.into() }),
                "{fs}"
            );
        }

        // A signature lsblk does not report, found by wipefs.
        assert_eq!(
            assess(&disk("/dev/sdb"), &["zfs_member".into()], &system()),
            Some(Refusal::Signature {
                found: "zfs_member".into()
            })
        );
    }

    #[test]
    fn a_mounted_disk_or_partition_is_refused() {
        let mut d = disk("/dev/sdb");
        d.mountpoints = vec![Some("/mnt".into())];
        assert_eq!(
            assess(&d, &[], &system()),
            Some(Refusal::Mounted { at: "/mnt".into() })
        );
        let mut d = disk("/dev/sdb");
        d.children = vec![Probe {
            path: "/dev/sdb1".into(),
            kind: "part".into(),
            mountpoints: vec![None, Some("/media/x".into())],
            ..Probe::default()
        }];
        assert_eq!(
            assess(&d, &[], &system()),
            Some(Refusal::Mounted {
                at: "/media/x".into()
            })
        );
    }

    #[test]
    fn read_only_removable_usb_small_and_other_transports_are_refused() {
        let mut d = disk("/dev/sdb");
        d.ro = true;
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::ReadOnly));
        let mut d = disk("/dev/sdb");
        d.tran = Some("usb".into());
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::Usb));
        let mut d = disk("/dev/sdb");
        d.rm = true;
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::Removable));
        let mut d = disk("/dev/sdb");
        d.size = MIN_BYTES - 1;
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::TooSmall));
        let mut d = disk("/dev/nvme1n1");
        d.tran = Some("nvme".into());
        assert_eq!(assess(&d, &[], &system()), Some(Refusal::OtherTransport));
    }

    #[test]
    fn loops_roms_and_partitions_are_not_disks() {
        for kind in ["loop", "rom", "part", "crypt", "lvm"] {
            let mut d = disk("/dev/x");
            d.kind = kind.into();
            assert_eq!(
                assess(&d, &[], &system()),
                Some(Refusal::NotADisk),
                "{kind}"
            );
        }
    }

    #[test]
    fn only_plain_kernel_names_under_dev_are_valid_paths() {
        assert!(valid_path("/dev/sdb"));
        assert!(valid_path("/dev/nvme1n1"));
        for bad in [
            "/dev/",
            "sdb",
            "/dev/../etc/passwd",
            "/dev/mapper/persist",
            "/dev/sdb1 ",
            "/dev/SDB",
            "/dev/sd-b",
            "/tmp/sdb",
        ] {
            assert!(!valid_path(bad), "{bad}");
        }
    }

    #[test]
    fn confirmation_is_the_exact_disk_name() {
        assert!(confirmed("/dev/sdb", "sdb"));
        assert!(confirmed("/dev/sdb", " sdb "));
        for typed in ["", "SDB", "/dev/sdb", "sda", "sdb1", "yes"] {
            assert!(!confirmed("/dev/sdb", typed), "{typed}");
        }
    }

    #[test]
    fn the_plan_is_pvcreate_then_vgextend_with_no_yes_flag() {
        let plan = plan("/dev/sdb");
        assert_eq!(
            plan,
            vec![
                vec!["pvcreate", "/dev/sdb"],
                vec!["vgextend", "persist-vg", "/dev/sdb"],
            ]
        );
        assert!(plan
            .iter()
            .flatten()
            .all(|a| a != "--yes" && a != "-y" && a != "-ff"));
    }

    #[test]
    fn parses_lsblk_in_both_boolean_spellings_and_wipefs() {
        let json = r#"{"blockdevices":[
          {"name":"/dev/sda","type":"disk","size":512110190592,"rm":false,"ro":false,"tran":"sata","fstype":null,"pttype":"gpt","mountpoints":[null],"model":"Samsung SSD","serial":"S1","children":[
            {"name":"/dev/sda1","type":"part","size":536870912,"rm":false,"ro":false,"tran":null,"fstype":"vfat","pttype":"gpt","mountpoints":["/boot"]}
          ]},
          {"name":"/dev/sdb","type":"disk","size":"1000204886016","rm":"0","ro":"0","tran":"sata","fstype":null,"pttype":null,"mountpoints":[null],"model":"WD Blue ","serial":"W2"}
        ]}"#;
        let disks = parse_lsblk(json).unwrap();
        assert_eq!(disks.len(), 2);
        assert_eq!(
            disks[0].children[0].mountpoints,
            vec![Some("/boot".to_string())]
        );
        assert_eq!(disks[1].size, 1_000_204_886_016);
        assert!(!disks[1].rm);
        assert_eq!(assess(&disks[1], &[], &system()), None);
        assert_eq!(
            Candidate::of(&disks[1], None).model.as_deref(),
            Some("WD Blue")
        );

        assert_eq!(parse_wipefs("").unwrap(), Vec::<String>::new());
        assert_eq!(
            parse_wipefs(r#"{"signatures":[{"device":"sdb","offset":"0x438","type":"ext4"}]}"#)
                .unwrap(),
            vec!["ext4".to_string()]
        );
    }
}
