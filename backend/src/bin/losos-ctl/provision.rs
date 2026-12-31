//! `losos-ctl provision`, the installer of a PC that booted from the network,
//! and `offer-image`, the box's answer to the edge that boots them.

use std::process::{Command, ExitCode};

use clap::Args;
use losos_ctl::autoprovision::{Mesh, MeshVar, StagePath};
use losos_ctl::install_screen::Row;
use losos_ctl::installer_io::Splash;
use losos_ctl::provision::{Disks, ImageOffer, LeaseAt, Outcome};
use losos_installer_core::mesh::Refusal;

use super::{install_failed, install_flow, InstallArgs};

/// Where the settings are, then everything the installer itself takes.
#[derive(Args, losos_fields::Fields)]
#[fields(get)]
pub(super) struct ProvisionArgs {
    /// The address the edge hands this PC its settings at. Default: the one
    /// on the kernel's command line (`losos.lease=`).
    #[arg(long, value_name = "URL")]
    lease: Option<String>,
    #[command(flatten)]
    install: InstallArgs,
}

impl ProvisionArgs {
    /// Take the settings and install with them, or restart to the PC's own
    /// disk. The PC restarts by itself after both.
    pub(super) fn run(&self) -> ExitCode {
        let on_medium = std::env::var_os("LOSOS_INSTALLER_ISO").is_some();
        let splash = Splash::detect().filter(|_| on_medium);
        match self.settings(splash) {
            Ok(true) => {
                let done = install_flow(&self.install, true);
                if done == ExitCode::SUCCESS && on_medium {
                    Self::restart();
                }
                done
            }
            Ok(false) => {
                eprintln!("autoprovision: starting from this PC's own disk");
                if on_medium {
                    Self::restart();
                }
                ExitCode::SUCCESS
            }
            Err(error) => install_failed(splash, &format!("{error:#}")),
        }
    }

    /// Whether there are settings to install with. They are staged then, and
    /// the environment names them to the install.
    fn settings(&self, splash: Option<Splash>) -> anyhow::Result<bool> {
        let Some(at) = LeaseAt::find(self.lease.as_deref()) else {
            anyhow::bail!("{}", Refusal::NoAddress);
        };
        let used = Disks::used(self.install.drives.clone().map(|drives| drives.0))?;
        let tell = || {
            if let Some(splash) = splash {
                splash.show(&[
                    Row::Head("This PC's disks hold data".into()),
                    Row::Gap,
                    Row::Plain("To erase them and install LosOS, accept".into()),
                    Row::Plain("this PC on the edge's page, under New PCs.".into()),
                    Row::Gap,
                    Row::Current("Starting its own system in two minutes".into()),
                ]);
            }
        };
        let Outcome::Settings(lease) = at.settle(used, tell)? else {
            return Ok(false);
        };
        let trusted = Mesh::keys_from(MeshVar::TrustedKeys.value().as_deref());
        let stage = LeaseAt::stage(&lease, &trusted, StagePath::Dir.as_str().as_ref())?;
        std::env::set_var(MeshVar::Stage.name(), stage);
        std::env::set_var(MeshVar::TrustedKeys.name(), lease.key());
        Ok(true)
    }

    fn restart() {
        let _ = Command::new("systemctl").arg("reboot").status();
    }

    /// Answer the DISCOVER on stdin.
    pub(super) fn offer_image() -> ExitCode {
        tracing_subscriber::fmt()
            .with_writer(std::io::stderr)
            .init();
        match ImageOffer::answer_discover() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("losos-ctl offer-image: {error:#}");
                ExitCode::FAILURE
            }
        }
    }
}
