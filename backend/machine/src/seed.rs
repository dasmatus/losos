//! Writing the cloud-init seed ([`SeedPlan`]).

use anyhow::Context as _;
use losos_machine_core::SeedPlan;

use crate::program::Run;

/// The seed of one machine.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Seed<'a> {
    plan: SeedPlan<'a>,
}

impl Seed<'_> {
    /// Write the seed disk. It is made at every start, in memory, so what
    /// the renter wrote is never on the box's own disk.
    ///
    /// # Errors
    /// A tool fails, or the secret cannot be read.
    pub(crate) async fn write(&self) -> anyhow::Result<()> {
        let (plan, paths) = (&self.plan, self.plan.paths());
        let given = std::fs::read(paths.user_data());
        let user = match given {
            Ok(text) => text,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => {
                SeedPlan::no_user_data().into()
            }
            Err(why) => return Err(why).context("reading the cloud-init secret"),
        };
        let files = paths.seed_files();
        std::fs::create_dir_all(&files)?;
        std::fs::write(plan.user_data(), user)?;
        std::fs::write(plan.meta_data(), plan.meta())?;
        let seed = paths.seed();
        std::fs::File::create(&seed)?.set_len(SeedPlan::bytes())?;
        Run::output(Run::new(plan.format()).command()).await?;
        Run::output(Run::new(plan.copy()).command()).await?;
        std::fs::remove_dir_all(&files)?;
        Run::give(seed.as_ref())
    }
}
