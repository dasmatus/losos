//! Why a disk is not offered.

use super::{Probe, System};
use alloc::format;
use alloc::string::{String, ToString};
use serde::Serialize;

/// Why a disk is not offered. The owner reads [`Refusal::sentence`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum Refusal {
    /// A partition, a loop device or the like.
    NotADisk,
    /// It cannot be written.
    ReadOnly,
    /// It can be pulled out, and the box starts only with every disk.
    Removable,
    /// The same, for a disk on USB.
    Usb,
    /// Under 1 GiB.
    TooSmall,
    /// The box already lives on it.
    SystemDisk,
    /// It has partitions.
    Partitions,
    /// It has a partition table, though no partitions.
    PartitionTable {
        /// The kind of table.
        table: String,
    },
    /// It has a filesystem, RAID, LUKS or LVM signature.
    Signature {
        /// The signature's name.
        found: String,
    },
    /// It, or something on it, is mounted.
    Mounted {
        /// Where.
        at: String,
    },
    /// The initrd may lack its driver: no disk the box starts from is
    /// connected this way.
    OtherTransport,
}

impl Refusal {
    /// The refusal as the owner reads it.
    #[must_use]
    pub fn sentence(&self) -> String {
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

impl System {
    /// Why `disk` may not be added, given its signatures; `None` means it is
    /// blank. The order puts the sentence that best explains it first.
    #[must_use]
    pub fn refusal(&self, disk: &Probe, signatures: &[String]) -> Option<Refusal> {
        if *disk.kind() != "disk" {
            return Some(Refusal::NotADisk);
        }
        if self.disks().contains(disk.path()) {
            return Some(Refusal::SystemDisk);
        }
        self.contents(disk, signatures)
            .or_else(|| self.connection(disk))
    }

    /// What on the disk could be lost.
    fn contents(&self, disk: &Probe, signatures: &[String]) -> Option<Refusal> {
        if let Some(at) = disk.mounted() {
            return Some(Refusal::Mounted { at: at.to_string() });
        }
        if !disk.children().is_empty() {
            return Some(Refusal::Partitions);
        }
        if let Some(table) = disk.pttype().clone().filter(|table| !table.is_empty()) {
            return Some(Refusal::PartitionTable { table });
        }
        disk.fstype()
            .iter()
            .chain(signatures)
            .find(|found| !found.is_empty() && !self.unfinished(disk.path(), found))
            .map(|found| Refusal::Signature {
                found: found.clone(),
            })
    }

    /// What about the disk itself could stop the box from starting: the
    /// volume group would span it. 1 GiB is the smallest worth adding.
    fn connection(&self, disk: &Probe) -> Option<Refusal> {
        if disk.ro() {
            Some(Refusal::ReadOnly)
        } else if disk.tran().as_deref() == Some("usb") {
            Some(Refusal::Usb)
        } else if disk.rm() {
            Some(Refusal::Removable)
        } else if disk.size() < 1 << 30 {
            Some(Refusal::TooSmall)
        } else if !self.transports().is_empty() && !self.transports().contains(disk.tran()) {
            Some(Refusal::OtherTransport)
        } else {
            None
        }
    }
}
