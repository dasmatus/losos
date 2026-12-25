//! The machine's disk: made once from the image, then left alone.

use std::path::Path;

use anyhow::Context as _;
use losos_machine_core::{DiskPlan, FetchPlan};

use crate::fetch::Fetch;
use crate::hold::Hold;
use crate::program::Run;
use crate::tries::Tries;
use crate::unpack::Unpack;

/// The disk of one machine.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Disk<'a> {
    plan: DiskPlan<'a>,
}

impl Disk<'_> {
    /// Make the disk unless an earlier start has made it.
    ///
    /// # Errors
    /// The image cannot be fetched, or is no disk this machine may use.
    pub(crate) async fn ready(&self) -> anyhow::Result<()> {
        if !Path::new(&self.plan.paths().root_disk()).exists() {
            self.make().await?;
        }
        self.efi_vars()
    }

    async fn make(&self) -> anyhow::Result<()> {
        let (paths, room) = (self.plan.paths(), self.plan.room());
        let tries = Tries::new(paths);
        tries.left()?;
        let fetched = paths.fetched();
        let hold = Hold::take(paths, self.plan.held())?;
        println!("fetching the machine's image");
        let fetch = Fetch::new(self.plan.spec().source(), FetchPlan::new(paths, room));
        hold.during(fetch.run()).await?;
        tries.begin()?;
        let unpack = Unpack::new(paths, room);
        let packing = unpack.packing()?;
        hold.during(unpack.undo(packing)).await?;
        println!("making the machine's disk");
        // The disk takes all of its own room at once, in place of this.
        drop(hold);
        if let Err(why) = self.convert().await {
            // A damaged download must not be gone on with next time.
            let _ = std::fs::remove_file(&fetched);
            return Err(why);
        }
        tries.done();
        std::fs::remove_file(&fetched).context("removing the download")
    }

    /// Make the disk of the image, as the guest's user.
    async fn convert(&self) -> anyhow::Result<()> {
        let plan = &self.plan;
        let told = Run::output(Run::new(plan.info()).as_guest()).await?;
        let format = plan.format(&told)?;
        let draft = plan.paths().draft();
        std::fs::File::create(&draft).context("starting the disk")?;
        Run::give(draft.as_ref())?;
        Run::output(Run::new(plan.convert(format)).as_guest()).await?;
        Run::output(Run::new(plan.grow()).as_guest()).await?;
        std::fs::rename(&draft, plan.paths().root_disk()).context("keeping the disk")
    }

    /// Give a UEFI machine its own copy of the firmware's settings.
    fn efi_vars(&self) -> anyhow::Result<()> {
        let paths = self.plan.paths();
        let vars = paths.efi_vars();
        if !self.plan.spec().efi() || Path::new(&vars).exists() {
            return Ok(());
        }
        let blank = std::fs::read(paths.efi_vars_blank()).context("the UEFI firmware")?;
        let draft = paths.draft();
        std::fs::write(&draft, blank).context("writing the UEFI settings")?;
        Run::give(draft.as_ref())?;
        std::fs::rename(&draft, &vars).context("keeping the UEFI settings")
    }
}
