//! The cloud-init seed: a small `cidata` disk (the `NoCloud` source) with
//! the machine's name and what its renter wrote.

use anyhow::Context as _;

use crate::paths::Paths;
use crate::program::Program;

/// The seed of one machine.
pub(crate) struct Seed<'a> {
    pub name: &'a str,
    pub paths: &'a Paths,
}

impl Seed<'_> {
    /// Write the seed disk. It is made at every start, in memory, so what
    /// the renter wrote is never on the box's own disk.
    ///
    /// # Errors
    /// A tool fails, or the secret cannot be read.
    pub(crate) async fn write(&self) -> anyhow::Result<()> {
        let given = std::fs::read(self.paths.user_data());
        let user = match given {
            Ok(text) => text,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => b"#cloud-config\n".to_vec(),
            Err(why) => return Err(why).context("reading the cloud-init secret"),
        };
        let files = self.paths.run().join("seed");
        std::fs::create_dir_all(&files)?;
        std::fs::write(files.join("user-data"), user)?;
        std::fs::write(files.join("meta-data"), self.meta())?;
        let seed = self.paths.seed();
        std::fs::File::create(&seed)?.set_len(1 << 20)?;
        let format = Program::new("mkfs.vfat", &["-n", "CIDATA"]).path(&seed);
        Program::output(format.command()).await?;
        let copy = Program::new("mcopy", &["-i"])
            .path(&seed)
            .path(&files.join("user-data"))
            .path(&files.join("meta-data"));
        let mut command = copy.command();
        command.arg("::");
        Program::output(command).await?;
        std::fs::remove_dir_all(&files)?;
        Program::give(&seed)
    }

    fn meta(&self) -> String {
        format!("instance-id: {0}\nlocal-hostname: {0}\n", self.name)
    }
}
