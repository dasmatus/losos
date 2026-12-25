//! What the machine's unit tells the worker, as environment variables.

use std::env;
use std::ffi::OsString;
use std::net::{Ipv4Addr, SocketAddr};

use anyhow::Context as _;
use losos_t3_core::{FilePath, Secret};

use crate::home::Home;

/// `LOSOS_T3_LISTEN` (an address and a port), `LOSOS_T3_SECRET_FILE` (it
/// holds the secret in hex), `LOSOS_T3_HOME` as the edge calls it, `LOSOS_T3_HOME_AT`
/// if it lies elsewhere, `LOSOS_T3_LOOPBACK`, and `LOSOS_T3_USER` (`uid:gid`), who
/// runs the agents when the worker itself is root.
pub(crate) struct Settings {
    home: Home,
    user: Option<(u32, u32)>,
    loopback: Ipv4Addr,
}

impl Settings {
    pub(crate) fn read() -> anyhow::Result<Self> {
        let home = env::var("LOSOS_T3_HOME").or_else(|_| env::var("HOME"));
        let home = Home::new(FilePath::new(home.context("LOSOS_T3_HOME is not set")?)?);
        let home = match env::var_os("LOSOS_T3_HOME_AT") {
            Some(at) => home.lying_at(at.into()),
            None => home,
        };
        let user = match env::var("LOSOS_T3_USER") {
            Ok(user) => Some(Self::user_of(&user).context("LOSOS_T3_USER is not uid:gid")?),
            Err(_) => None,
        };
        let loopback = env::var("LOSOS_T3_LOOPBACK").ok();
        let loopback = loopback.map_or(Ok(Ipv4Addr::LOCALHOST), |text| text.parse());
        Ok(Self {
            home,
            user,
            loopback: loopback.context("LOSOS_T3_LOOPBACK is not an address")?,
        })
    }

    fn user_of(text: &str) -> Option<(u32, u32)> {
        let (user, group) = text.split_once(':')?;
        Some((user.parse().ok()?, group.parse().ok()?))
    }

    pub(crate) fn home(&self) -> &Home {
        &self.home
    }

    pub(crate) fn user(&self) -> Option<(u32, u32)> {
        self.user
    }

    /// Where the agent finds T3 Code. The tests, with both ends on one
    /// computer, need another one than the edge's.
    pub(crate) fn loopback(&self) -> Ipv4Addr {
        self.loopback
    }

    /// The variables a session gets, and from it the agent. The unit's
    /// others tell where the secret lies, so only these go on.
    pub(crate) fn handed_on() -> impl Iterator<Item = (&'static str, OsString)> {
        [
            "PATH",
            "HOME",
            "USER",
            "LOGNAME",
            "SHELL",
            "LANG",
            "LC_ALL",
            "TZ",
            "XDG_RUNTIME_DIR",
            "LOSOS_T3_HOME",
            "LOSOS_T3_HOME_AT",
            "LOSOS_T3_LOOPBACK",
        ]
        .into_iter()
        .filter_map(|name| Some((name, env::var_os(name)?)))
    }

    pub(crate) fn address() -> anyhow::Result<SocketAddr> {
        let address = env::var("LOSOS_T3_LISTEN").unwrap_or_else(|_| "0.0.0.0:80".into());
        address
            .parse()
            .context("LOSOS_T3_LISTEN is not an address and a port")
    }

    pub(crate) fn secret() -> anyhow::Result<Secret> {
        let path = env::var("LOSOS_T3_SECRET_FILE").context("LOSOS_T3_SECRET_FILE is not set")?;
        let text = std::fs::read_to_string(&path).with_context(|| format!("reading {path}"))?;
        Secret::read(&text).with_context(|| format!("{path} does not hold a secret"))
    }
}
