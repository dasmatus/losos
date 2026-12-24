//! One virtual machine as a container. A Swarm service runs this as its
//! only process: it fetches the machine's disk once into the service's
//! volume, writes the cloud-init seed, runs QEMU as a user of its own, and
//! turns Swarm's stop into the guest's power button. `losos-machine check`
//! is the health check: well once QEMU runs. Rules: `losos-machine-core`.

mod disk;
mod fetch;
mod hold;
mod program;
mod qmp;
mod seed;
mod supervise;
mod tries;
mod unpack;

use anyhow::Context as _;
use losos_machine_core::{Paths, Spec};

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    let paths = Paths::in_container();
    if std::env::args().nth(1).as_deref() == Some("check") {
        return qmp::Qmp::running(paths.monitor().as_ref()).await;
    }
    let text = std::env::var("LOSOS_MACHINE").context("LOSOS_MACHINE is not set")?;
    let spec = Spec::parse(&text)?;
    supervise::Machine::new(spec, paths).run().await
}
