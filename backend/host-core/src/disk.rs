//! df, vgs and pvs.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anyhow::Context;
use losos_state_core::add_disk::{Probe, System};

/// The space of a volume.
#[derive(Debug, Clone, Copy)]
pub struct Space;

impl Space {
    /// df's arguments for one byte `column` of `mount`.
    // `-B1`, not `-h`: the number is compared before and after a grow to
    // decide whether it did anything, so a value rounded to "1.6T" would
    // report no change for the first 50 GB.
    #[must_use]
    pub fn df_args(column: &str, mount: &str) -> [String; 3] {
        [
            "-B1".to_string(),
            format!("--output={column}"),
            mount.to_string(),
        ]
    }

    /// The number df printed under its header.
    ///
    /// # Errors
    /// When there is none.
    pub fn df(text: &str, column: &str) -> anyhow::Result<u64> {
        text.lines()
            .nth(1)
            .and_then(|line| line.trim().parse().ok())
            .with_context(|| format!("no {column} in df output: {text:?}"))
    }

    /// vgs's arguments for the free extents of `group` and their size, two
    /// numbers with no locale formatting to parse.
    #[must_use]
    pub fn vgs_args(group: &str) -> [&str; 7] {
        [
            "--noheadings",
            "--nosuffix",
            "--units",
            "b",
            "-o",
            "vg_free_count,vg_extent_size",
            group,
        ]
    }

    /// The free extents and the bytes of one, out of vgs's answer.
    ///
    /// # Errors
    /// When either is missing.
    pub fn vgs(text: &str) -> anyhow::Result<(u64, u64)> {
        let mut fields = text.split_whitespace();
        let mut number = |what: &str| {
            fields
                .next()
                .and_then(|field| field.parse().ok())
                .with_context(|| format!("no {what} in vgs output: {text:?}"))
        };
        Ok((number("free-extent count")?, number("extent size")?))
    }
}

/// The disks the system lives on.
#[derive(Debug, Clone, Copy)]
pub struct Disks;

impl Disks {
    /// pvs's arguments for the physical volumes of `group`.
    #[must_use]
    pub fn pvs_args(group: &str) -> [String; 5] {
        [
            "--noheadings",
            "-o",
            "pv_name",
            "--select",
            &format!("vg_name={group}"),
        ]
        .map(ToString::to_string)
    }

    /// Whether `disk` is `device` or holds it somewhere below (a partition,
    /// or a mapping on one).
    #[must_use]
    pub fn holds(disk: &Probe, device: &str) -> bool {
        *disk.path() == device
            || disk
                .children()
                .iter()
                .any(|child| Self::holds(child, device))
    }

    /// Add to `system` the whole disk under each of `parts`, once each.
    pub fn add_to(system: &mut System, devices: &[Probe], parts: &[String]) {
        let under: Vec<&Probe> = parts
            .iter()
            .filter_map(|part| devices.iter().find(|disk| Self::holds(disk, part)))
            .collect();
        for disk in under {
            if !system.disks().contains(disk.path()) {
                system.disks_mut().push(disk.path().clone());
                system.transports_mut().push(disk.tran().clone());
            }
        }
    }
}
