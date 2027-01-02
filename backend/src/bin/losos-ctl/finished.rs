//! The installer's last screen on the medium's splash: what happened, the
//! memory and processor spikes, and the offer to send a report.

use super::offer_report;
use losos_ctl::install_report;
use losos_ctl::install_screen;
use losos_ctl::installer_io::Splash;
use losos_report::install;
use std::time::Duration;

/// A finished install, shown on the splash.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Finished {
    splash: Splash,
    product: install_screen::Product,
    /// The disk was written, not only planned.
    installed: bool,
    tpm: bool,
    /// Nobody has to be there: it restarts by itself after a while.
    unattended: bool,
}

impl Finished {
    /// Show the result, wait for a key, and restart when a disk was written.
    pub(crate) fn show(&self, spikes: &[install::Spike]) {
        let target = install_report::target();
        let report = target
            .as_ref()
            .and_then(|_| install::spike_report(spikes, &install_report::system(), true));
        let offer = if report.is_some() {
            install_screen::Offer::Report
        } else {
            install_screen::Offer::None
        };
        let lines: Vec<String> = spikes.iter().map(install::Spike::line).collect();
        let rows = install_screen::Ending::finished(
            self.product,
            self.installed,
            self.tpm,
            &lines,
            &offer,
        );
        if let (Some(target), Some(report), false) = (target, report, self.unattended) {
            offer_report(self.splash, &rows, &target, &report);
        } else {
            self.splash.show(&rows);
            let wait = self.unattended.then(|| Duration::from_secs(20));
            self.splash.key(None, wait, |_| {});
        }
        if self.installed {
            // The medium can come out now; nothing on it is needed again.
            // If the restart fails, the login wrapper takes over with a shell.
            let _ = std::process::Command::new("systemctl")
                .arg("reboot")
                .status();
        }
    }
}
