//! Which edge the tunnel units (modules/proxy.nix) dial: written to
//! `$LOSOS_EDGE_PATH_FILE` after every scan, and the units told when it
//! changed.

use super::edge_path::EdgePathFiles;
use super::{edge_path_file, IoLosos};
use crate::edge::{Drive, EdgePath, EdgeStatus, Manager, PathEnv, Source, Units};
use std::path::PathBuf;
use std::process::Command;

/// What modules/proxy/lososd.nix tells the driver.
#[derive(Clone, Copy)]
enum Told {
    NoneFile,
    PinDir,
    ConfiguredPin,
    ConfiguredUrl,
    /// `joined` on a box that is not reachable from outside: the units run
    /// only for the local gateway an administrator connected the box to.
    When,
}

impl Told {
    fn text(self) -> Option<String> {
        let name = match self {
            Self::NoneFile => "LOSOS_EDGE_NONE_FILE",
            Self::PinDir => "LOSOS_EDGE_PIN_DIR",
            Self::ConfiguredPin => "LOSOS_EDGE_TUNNEL_PIN_FILE",
            Self::ConfiguredUrl => "LOSOS_EDGE_URL",
            Self::When => "LOSOS_EDGE_LINK",
        };
        std::env::var(name).ok().filter(|text| !text.is_empty())
    }
}

impl IoLosos {
    /// Tell the tunnel units which edge the scan chose, and start, restart or
    /// stop them on a change ([`Drive::decide`]).
    /// Without `$LOSOS_EDGE_PATH_FILE` there are none. `systemctl` does not
    /// block: a unit slow to stop must not delay the next scan.
    pub(super) fn drive_edge_path(&self, status: &EdgeStatus) {
        let Some(path_file) = edge_path_file() else {
            return;
        };
        let none_file = Told::NoneFile
            .text()
            .map_or_else(|| path_file.with_file_name("edge-none"), PathBuf::from);
        let had_none = none_file.exists();
        let prev = std::fs::read_to_string(&path_file).ok();
        let files = EdgePathFiles::new(path_file, none_file);
        if !self.links_to(status) {
            if prev.is_some() || had_none {
                tracing::info!("no gateway to link to: the tunnel units stop");
                files.clear();
            }
            return;
        }

        let next = status
            .path()
            .as_ref()
            .map(|path| PathEnv::render(path, Self::tunnel_pin(path).as_deref()));
        let action = Drive::decide(prev.as_deref(), had_none, next.as_deref());
        if !files.write(prev.as_deref(), had_none, next.as_deref()) {
            return;
        }
        let verb = match action {
            Drive::Restart => "restart",
            Drive::Stop => "stop",
            Drive::Nothing => return,
        };
        if let Some(path) = status.path() {
            tracing::info!(edge = %path.url(), tunnel = %path.tunnel(), source = ?path.source(), "edge path: {verb} the tunnel units");
        } else {
            tracing::info!("no edge in reach: {verb} the tunnel units");
        }
        files.tell_units(verb, next.as_deref());
        Self::follow_cluster(prev.as_deref(), next.as_deref());
    }

    /// Whether the box keeps a link to the edge it would use. One that is
    /// reachable from outside always does; any other only to the local
    /// gateway an administrator connected it to, which manages it over that
    /// link.
    fn links_to(&self, status: &EdgeStatus) -> bool {
        Told::When.text().as_deref() != Some("joined")
            || Manager::active(self.managed_by().as_deref(), status)
            || Manager::joined(&self.picked(), status).is_some()
    }

    /// Where the certificate of the edge at `path` is pinned. The configured
    /// one's at losos.edgeGateway.tunnelPinFile; any other (a LAN gateway, an
    /// official peer the configured edge listed) under the pin dir by its
    /// host, so a second edge never inherits the first's certificate.
    fn tunnel_pin(path: &EdgePath) -> Option<String> {
        let configured = Told::ConfiguredPin.text()?;
        let url = Told::ConfiguredUrl.text();
        let own = path.source() == Source::Configured
            && url.as_deref().map(|url| url.trim_end_matches('/')) == Some(path.url().as_str());
        match Told::PinDir.text() {
            Some(dir) if !own => Some(format!("{dir}/{}", PathEnv::pin_file_name(path.url()))),
            _ => Some(configured),
        }
    }

    /// Into another secondary cluster: the mesh join runs again against it,
    /// and the agent follows (modules/cluster.nix). `try-restart` leaves a
    /// box whose mesh is off alone.
    fn follow_cluster(prev: Option<&str>, next: Option<&str>) {
        if !PathEnv::moved_cluster(prev, next) {
            return;
        }
        tracing::info!("the box moved to another secondary cluster: joining its mesh");
        let _ = Command::new("systemctl")
            .args(["try-restart", "--no-block"])
            .args(Units::Mesh.names())
            .output();
    }
}
