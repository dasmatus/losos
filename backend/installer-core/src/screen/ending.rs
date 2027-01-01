//! The panel once the install ended, one way or the other.

use super::text::Text;
use super::{Offer, Product, Row};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

/// How the install ended.
pub struct Ending;

impl Ending {
    /// How it ended when it worked, with what was seen meanwhile (`spikes`,
    /// one line each) and what the installer offers to do about it.
    /// `installed` is false for the runs that stop after the disks
    /// (`--disko-script`, `--no-install`).
    #[must_use]
    pub fn finished(
        product: Product,
        installed: bool,
        tpm: bool,
        spikes: &[String],
        offer: &Offer,
    ) -> Vec<Row> {
        let any = if *offer == Offer::Report {
            "any other key"
        } else {
            "any key"
        };
        let mut rows = if installed {
            vec![
                Row::Head(format!("{} is installed", product.name())),
                Row::Gap,
                Row::Strong(format!("Remove the stick, then press {any} to restart.")),
                Row::Muted(product.afterwards().into()),
            ]
        } else {
            vec![
                Row::Head("The disks are ready".into()),
                Row::Gap,
                Row::Muted("This run stopped before installing the system.".into()),
            ]
        };
        if !tpm {
            rows.extend([
                Row::Gap,
                Row::Warn("No TPM chip holds the disk key.".into()),
                Row::Muted("It is on the unencrypted boot partition,".into()),
                Row::Muted("so anyone who takes the disk can read your files.".into()),
            ]);
        }
        rows.extend(Offer::spike_rows(spikes));
        if *offer == Offer::Report {
            rows.extend(Offer::report_rows());
        }
        rows
    }

    /// How it ended when it failed, with what was seen meanwhile and what the
    /// installer offers to do about it.
    #[must_use]
    pub fn failed(error: &str, spikes: &[String], offer: &Offer) -> Vec<Row> {
        let mut rows = vec![Row::Warn("The install failed".into()), Row::Gap];
        rows.extend(Text::rows(&Text::sentence(error), Row::Plain));
        rows.extend(Offer::spike_rows(spikes));
        match offer {
            Offer::None => {}
            Offer::Documented { title, url } => rows.extend([
                Row::Gap,
                Row::Strong(format!("The handbook explains this: {title}")),
                Row::Muted(format!(
                    "On a phone or another computer: {}",
                    url.trim_start_matches("https://")
                )),
            ]),
            Offer::Report => rows.extend(Offer::report_rows()),
        }
        let shell = if *offer == Offer::Report {
            "Press any other key for a shell."
        } else {
            "Press any key for a shell."
        };
        rows.extend([
            Row::Gap,
            Row::Muted("The full command log is on tty2 (Alt+F2).".into()),
            Row::Muted(shell.into()),
        ]);
        rows
    }
}

#[cfg(test)]
mod tests;
