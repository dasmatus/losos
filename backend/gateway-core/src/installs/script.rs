//! What a PC that booted from the network does next, as an iPXE script.

use core::fmt;

use super::Image;

/// The answer to a PC's boot request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script<'text> {
    /// Start what is on its own disk.
    Disk,
    /// No image is ready now: ask again. A PC an admin accepted asks for as
    /// long as it takes, any other starts its own disk after a while.
    Prepare { accepted: bool },
    /// Load the installer. It writes nothing before it has the lease.
    Install {
        image: &'text Image,
        lease: &'text str,
    },
}

impl Script<'_> {
    /// The parameter the script finds on the kernel's command line.
    #[must_use]
    pub fn lease_parameter() -> &'static str {
        "losos.lease="
    }

    /// The address in a kernel's command line, for the installer.
    #[must_use]
    pub fn lease_in(cmdline: &str) -> Option<&str> {
        cmdline
            .split_whitespace()
            .find_map(|word| word.strip_prefix(Self::lease_parameter()))
            .filter(|address| address.starts_with("http://"))
    }
}

impl fmt::Display for Script<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("#!ipxe\n")?;
        match self {
            Self::Disk => out.write_str(
                "echo LosOS: starting from this PC's own disk\nset own_disk 1\nexit 0\n",
            ),
            Self::Prepare { accepted } => {
                out.write_str("echo LosOS: a box is preparing the image for this PC\n")?;
                if *accepted {
                    out.write_str("set tries:int32 0\n")?;
                }
                // nix/netboot-loader.nix reads both variables.
                out.write_str("sleep 10\nexit 0\n")
            }
            Self::Install { image, lease } => {
                writeln!(
                    out,
                    "echo LosOS: loading the installer from {}",
                    image.address()
                )?;
                writeln!(
                    out,
                    "kernel {} {} {}{lease} || exit 0",
                    image.file("bzImage"),
                    image.cmdline(),
                    Self::lease_parameter()
                )?;
                writeln!(out, "initrd {} || exit 0", image.file("initrd"))?;
                out.write_str("boot\n")
            }
        }
    }
}

#[cfg(test)]
mod tests;
