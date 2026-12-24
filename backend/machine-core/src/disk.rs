//! How large a machine's disk is, which images it may be made from, and the
//! programs that make it.

use alloc::string::ToString as _;

use anyhow::{bail, ensure};
use serde_json::Value;

use crate::paths::Paths;
use crate::program::Program;
use crate::room::Room;
use crate::spec::Spec;

/// The making of one machine's disk.
pub struct DiskPlan<'a> {
    pub spec: &'a Spec,
    pub paths: &'a Paths,
}

impl DiskPlan<'_> {
    /// The most bytes an image of that size takes as a file: a full QCOW2
    /// is a little larger than the disk in it.
    #[must_use]
    pub fn room(&self) -> u64 {
        self.bytes() + self.bytes() / 1024 + (16 << 20)
    }

    /// The download and the whole disk beside each other, and 8 GiB the
    /// box keeps. One that does not fit never runs: its buyer is paid back.
    #[must_use]
    pub fn held(&self) -> Room {
        Room {
            whole: self.room().saturating_mul(2),
            spare: 8 << 30,
        }
    }

    /// Ask what the fetched image is, for [`Self::format`].
    #[must_use]
    pub fn info(&self) -> Program {
        Program::new("qemu-img", &["info", "--output=json"]).word(self.paths.fetched())
    }

    /// The image's format, from what [`Self::info`] wrote.
    ///
    /// # Errors
    /// It is no disk this machine may use.
    pub fn format(&self, told: &[u8]) -> anyhow::Result<&'static str> {
        Self::accept(&serde_json::from_slice(told)?, self.bytes())
    }

    /// Copy the image, of that format, into a QCOW2 of its own.
    #[must_use]
    pub fn convert(&self, format: &str) -> Program {
        let whole = "preallocation=falloc";
        let words = ["convert", "-f", format, "-O", "qcow2", "-o", whole];
        Program::new("qemu-img", &words)
            .word(self.paths.fetched())
            .word(self.paths.draft())
    }

    /// Grow the copy to the size that was sold. All of it is taken on the
    /// box now, so a guest that fills its disk later takes no more.
    #[must_use]
    pub fn grow(&self) -> Program {
        Program::new(
            "qemu-img",
            &["resize", "-f", "qcow2", "--preallocation=falloc"],
        )
        .word(self.paths.draft())
        .word(self.bytes().to_string())
    }

    fn bytes(&self) -> u64 {
        self.spec.disk_gib << 30
    }

    /// The image's format, when it is one that stands alone. One that names
    /// another file would read it from here, so it is refused.
    fn accept(info: &Value, room: u64) -> anyhow::Result<&'static str> {
        let inside = &info["format-specific"]["data"];
        ensure!(
            info["backing-filename"].is_null()
                && info["full-backing-filename"].is_null()
                && inside["data-file"].is_null(),
            "the image needs another file, so it cannot be used"
        );
        let size = info["virtual-size"].as_u64().unwrap_or(u64::MAX);
        ensure!(size <= room, "the image is larger than the machine's disk");
        match info["format"].as_str() {
            Some("qcow2") => Ok("qcow2"),
            Some("raw") => Ok("raw"),
            other => bail!("the image is {other:?}, not a QCOW2 or raw disk"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DiskPlan;
    use crate::paths::Paths;
    use crate::spec::Spec;
    use serde_json::json;

    #[test]
    fn only_a_disk_that_stands_alone_and_fits_is_taken() {
        let plain = json!({ "format": "qcow2", "virtual-size": 100 });
        assert_eq!(DiskPlan::accept(&plain, 100).expect("fits"), "qcow2");
        assert!(DiskPlan::accept(&plain, 99).is_err());
        for bad in [
            json!({ "format": "qcow2", "virtual-size": 1, "backing-filename": "/run/secrets/user-data" }),
            json!({ "format": "qcow2", "virtual-size": 1, "format-specific": { "data": { "data-file": "/etc/passwd" } } }),
            json!({ "format": "vmdk", "virtual-size": 1 }),
            json!({ "format": "raw" }),
        ] {
            assert!(DiskPlan::accept(&bad, 1 << 40).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_disk_is_copied_whole_and_grown_to_what_was_sold() {
        let spec = r#"{"name":"vm-1","source":{"http":"https://a.example/x"},"cpus":1,"memory_mib":1,"disk_gib":1,"port":1}"#;
        let spec = Spec::parse(spec).expect("a spec");
        let paths = Paths::in_container();
        let plan = DiskPlan {
            spec: &spec,
            paths: &paths,
        };
        assert_eq!(plan.room(), 1_091_567_616);
        assert_eq!(plan.held().whole, 2 * plan.room());
        assert_eq!(
            plan.convert("raw").words.join(" "),
            "convert -f raw -O qcow2 -o preallocation=falloc /disk/fetched.img /disk/root.part"
        );
        assert_eq!(
            plan.grow().words.join(" "),
            "resize -f qcow2 --preallocation=falloc /disk/root.part 1073741824"
        );
    }
}
