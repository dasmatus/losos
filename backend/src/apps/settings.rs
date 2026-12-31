//! What this build of the box says about apps, from lososd's environment
//! (`modules/apps/default.nix`).

use super::Config;

/// The settings of the apps, as the unit carries them.
pub(crate) struct Settings;

impl Settings {
    /// The box's rules for apps; `None` while apps are off, since only then
    /// is there no job to install one with.
    pub(crate) fn read() -> Option<Config> {
        std::env::var_os("LOSOS_APPS_JOB")?;
        let ports = Config::parse_port_range(&std::env::var("LOSOS_APPS_PORTS").ok()?)?;
        Some(
            Config::build()
                .ports(ports)
                .builtin(Self::words("LOSOS_APPS_BUILTIN"))
                .reserved(Self::ports(&Self::words("LOSOS_APPS_RESERVED_PORTS")))
                .taken(Self::taken(&Self::words("LOSOS_APPS_TAKEN_PORTS")))
                .done(),
        )
    }

    /// The words of a comma-separated list.
    fn words(name: &str) -> Vec<String> {
        let raw = std::env::var(name).unwrap_or_default();
        let words = raw.split(',').map(str::trim);
        words
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// Every port of a list.
    pub(super) fn ports(words: &[String]) -> Vec<u16> {
        words.iter().filter_map(|word| word.parse().ok()).collect()
    }

    /// Every `port=app` of a list.
    pub(super) fn taken(words: &[String]) -> Vec<(u16, String)> {
        let pairs = words.iter().filter_map(|word| word.split_once('='));
        pairs
            .filter_map(|(port, app)| Some((port.parse().ok()?, app.to_string())))
            .collect()
    }
}
