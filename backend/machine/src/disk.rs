//! The machine's disk: made once from the image, then left alone.

use std::path::Path;

use anyhow::{bail, ensure, Context as _};
use serde_json::Value;

use crate::fetch::Fetch;
use crate::hold::Hold;
use crate::paths::Paths;
use crate::program::Program;
use crate::spec::Spec;
use crate::tries::Tries;
use crate::unpack::Packing;

/// The disk of one machine.
pub(crate) struct Disk<'a> {
    pub spec: &'a Spec,
    pub paths: &'a Paths,
}

impl Disk<'_> {
    /// Make the disk unless an earlier start has made it.
    ///
    /// # Errors
    /// The image cannot be fetched, or is no disk this machine may use.
    pub(crate) async fn ready(&self) -> anyhow::Result<()> {
        if !self.paths.root_disk().exists() {
            self.make().await?;
        }
        self.efi_vars()
    }

    async fn make(&self) -> anyhow::Result<()> {
        let tries = Tries::of(self.paths);
        tries.left()?;
        let fetched = self.paths.fetched();
        // The download and the whole disk beside each other, and 8 GiB the
        // box keeps. One that does not fit never runs: its buyer is paid back.
        let hold = Hold::take(self.paths, self.room().saturating_mul(2), 8 << 30)?;
        println!("fetching the machine's image");
        let fetch = Fetch {
            source: &self.spec.source,
            paths: self.paths,
            room: self.room(),
        };
        hold.during(fetch.run()).await?;
        tries.begin()?;
        let packing = Packing::of(&fetched)?;
        hold.during(packing.undo(&fetched, self.room())).await?;
        println!("making the machine's disk");
        // The disk takes all of its own room at once, in place of this.
        drop(hold);
        if let Err(why) = self.convert(&fetched).await {
            // A damaged download must not be gone on with next time.
            let _ = std::fs::remove_file(&fetched);
            return Err(why);
        }
        tries.done();
        std::fs::remove_file(&fetched).context("removing the download")
    }

    /// Copy the image into a QCOW2 of its own, as the guest's user, and
    /// grow it to the size that was sold. All of it is taken on the box now,
    /// so a guest that fills its disk later takes no more.
    async fn convert(&self, image: &Path) -> anyhow::Result<()> {
        let info = Program::new("qemu-img", &["info", "--output=json"]).path(image);
        let told = Program::output(info.as_guest()).await?;
        let format = Self::accept(&serde_json::from_slice(&told)?, self.bytes())?;
        let draft = self.paths.draft();
        std::fs::File::create(&draft).context("starting the disk")?;
        Program::give(&draft)?;
        let whole = "preallocation=falloc";
        let words = ["convert", "-f", format, "-O", "qcow2", "-o", whole];
        let copy = Program::new("qemu-img", &words).path(image).path(&draft);
        Program::output(copy.as_guest()).await?;
        let mut grow = Program::new(
            "qemu-img",
            &["resize", "-f", "qcow2", "--preallocation=falloc"],
        );
        grow = grow.path(&draft);
        grow.words.push(self.bytes().to_string());
        Program::output(grow.as_guest()).await?;
        std::fs::rename(&draft, self.paths.root_disk()).context("keeping the disk")
    }

    fn bytes(&self) -> u64 {
        self.spec.disk_gib << 30
    }

    /// The most bytes an image of that size takes as a file: a full QCOW2
    /// is a little larger than the disk in it.
    fn room(&self) -> u64 {
        self.bytes() + self.bytes() / 1024 + (16 << 20)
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

    /// Give a UEFI machine its own copy of the firmware's settings.
    fn efi_vars(&self) -> anyhow::Result<()> {
        let vars = self.paths.efi_vars();
        if !self.spec.efi || vars.exists() {
            return Ok(());
        }
        let blank = std::fs::read(self.paths.efi_vars_blank()).context("the UEFI firmware")?;
        let draft = self.paths.draft();
        std::fs::write(&draft, blank).context("writing the UEFI settings")?;
        Program::give(&draft)?;
        std::fs::rename(&draft, &vars).context("keeping the UEFI settings")
    }
}

#[cfg(test)]
mod tests {
    use super::Disk;
    use serde_json::json;

    #[test]
    fn only_a_disk_that_stands_alone_and_fits_is_taken() {
        let plain = json!({ "format": "qcow2", "virtual-size": 100 });
        assert_eq!(Disk::accept(&plain, 100).expect("fits"), "qcow2");
        assert!(Disk::accept(&plain, 99).is_err());
        for bad in [
            json!({ "format": "qcow2", "virtual-size": 1, "backing-filename": "/run/secrets/user-data" }),
            json!({ "format": "qcow2", "virtual-size": 1, "format-specific": { "data": { "data-file": "/etc/passwd" } } }),
            json!({ "format": "vmdk", "virtual-size": 1 }),
            json!({ "format": "raw" }),
        ] {
            assert!(Disk::accept(&bad, 1 << 40).is_err(), "{bad}");
        }
    }
}
