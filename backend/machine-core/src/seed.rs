//! The cloud-init seed: a small `cidata` disk (the `NoCloud` source) with
//! the machine's name and what its renter wrote.

use alloc::format;
use alloc::string::String;

use crate::paths::Paths;
use crate::program::Program;

/// What goes into the seed of one machine, and how the disk is made.
pub struct SeedPlan<'a> {
    pub name: &'a str,
    pub paths: &'a Paths,
}

impl SeedPlan<'_> {
    /// The user data of a renter who wrote none.
    #[must_use]
    pub fn no_user_data() -> &'static str {
        "#cloud-config\n"
    }

    /// How large the disk is.
    #[must_use]
    pub fn bytes() -> u64 {
        1 << 20
    }

    #[must_use]
    pub fn user_data(&self) -> String {
        format!("{}/user-data", self.paths.seed_files())
    }

    #[must_use]
    pub fn meta_data(&self) -> String {
        format!("{}/meta-data", self.paths.seed_files())
    }

    /// What `meta-data` says.
    #[must_use]
    pub fn meta(&self) -> String {
        format!("instance-id: {0}\nlocal-hostname: {0}\n", self.name)
    }

    /// Put a file system on the empty disk.
    #[must_use]
    pub fn format(&self) -> Program {
        Program::new("mkfs.vfat", &["-n", "CIDATA"]).word(self.paths.seed())
    }

    /// Copy the two files onto it.
    #[must_use]
    pub fn copy(&self) -> Program {
        Program::new("mcopy", &["-i"])
            .word(self.paths.seed())
            .word(self.user_data())
            .word(self.meta_data())
            .word("::")
    }
}

#[cfg(test)]
mod tests {
    use super::SeedPlan;
    use crate::paths::Paths;

    #[test]
    fn a_seed_names_the_machine_and_holds_both_files() {
        let paths = Paths::in_container();
        let seed = SeedPlan {
            name: "vm-1",
            paths: &paths,
        };
        assert_eq!(seed.meta(), "instance-id: vm-1\nlocal-hostname: vm-1\n");
        assert_eq!(
            seed.format().words.join(" "),
            "-n CIDATA /run/machine/seed.img"
        );
        assert_eq!(
            seed.copy().words.join(" "),
            "-i /run/machine/seed.img /run/machine/seed/user-data /run/machine/seed/meta-data ::"
        );
    }
}
