//! How long the box waits for an edge, and how much it reads from one.

use core::time::Duration;

/// The waits of the edge scan and of the rules that follow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Between two scans. Short enough that an edge unplugged during a demo
    /// is noticed inside a minute; long enough that a browse plus two probes
    /// per cycle is nothing.
    Scan,
    /// How long the browse listens before it takes what it has. A LAN edge
    /// answers within a second; the rest covers resolved's second query, sent
    /// a second after the first. resolved sends *nothing* while nothing is
    /// found, so a quiet LAN costs exactly this long.
    Settle,
    /// Ceiling for one whole LAN browse, resolving included: what a resolved
    /// that accepts the call and then never answers can cost a scan.
    Browse,
    /// One `/health` probe. Loopback or LAN answers in milliseconds, the
    /// configured public edge in well under a second. Anything slower is not
    /// an edge this box can share through.
    Probe,
    /// How long an edge must have answered before a paused box shares again:
    /// three scans, so an edge that flaps does not cost a rebuild each way.
    Resume,
    /// The default of `losos.edgeGateway.pauseSharingAfter`: longer than an
    /// edge's or a router's own reboot, short enough that a box whose edge is
    /// gone stops waiting on it within the hour.
    Pause,
    /// How long a trusted gateway is believed without asking again.
    Trust,
}

impl Wait {
    #[must_use]
    pub fn secs(self) -> u64 {
        match self {
            Wait::Settle => 3,
            Wait::Probe => 5,
            Wait::Browse => 10,
            Wait::Scan => 20,
            Wait::Resume => 60,
            Wait::Pause | Wait::Trust => 600,
        }
    }

    #[must_use]
    pub fn duration(self) -> Duration {
        Duration::from_secs(self.secs())
    }
}

/// The most the box reads of one answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// One Varlink message. A browse reply is a few hundred bytes per
    /// instance and a resolve reply a few hundred more; anything near this is
    /// not resolved talking, and the reader stops rather than buffer it.
    VarlinkMessage,
    /// A gateway's answer: the event log is the large part.
    GatewayBody,
}

impl Limit {
    #[must_use]
    pub fn bytes(self) -> u64 {
        match self {
            Limit::VarlinkMessage | Limit::GatewayBody => 1 << 20,
        }
    }
}
