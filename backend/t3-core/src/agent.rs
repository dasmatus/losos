//! The three agents a shim stands in for.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Broken, FilePath, Root, Sort};

/// One of the command line agents T3 Code starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    /// `codex app-server`, over its standard streams.
    Codex,
    /// `claude`, over its standard streams.
    Claude,
    /// `opencode serve`, over a port.
    Opencode,
}

impl Agent {
    /// The agent whose program this is, by the last part of its path.
    #[must_use]
    pub fn of_program(program: &str) -> Option<Self> {
        match program.rsplit('/').next()? {
            "codex" => Some(Self::Codex),
            "claude" => Some(Self::Claude),
            "opencode" => Some(Self::Opencode),
            _ => None,
        }
    }

    /// The name of its program.
    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Opencode => "opencode",
        }
    }

    /// The key to ask the door with. T3 starts Claude in its project. It
    /// starts Codex in no particular folder, so those sessions share no key
    /// and spread. `OpenCode` keeps its sessions in one database, which only
    /// one box at a time may have open.
    #[must_use]
    pub fn key(self, project: Option<&FilePath>) -> String {
        match (self, project) {
            (Self::Opencode, _) => String::from("opencode"),
            (Self::Codex, _) | (Self::Claude, None) => String::new(),
            (Self::Claude, Some(project)) => format!("{} claude", project.shown()),
        }
    }

    /// Whether it is only asked for its version.
    #[must_use]
    pub fn asks_version(arguments: &[String]) -> bool {
        matches!(arguments, [only] if matches!(only.as_str(), "--version" | "-V" | "-v"))
    }

    /// The port `opencode serve` is to listen on.
    #[must_use]
    pub fn port(self, arguments: &[String]) -> Option<u16> {
        if self != Self::Opencode {
            return None;
        }
        let mut words = arguments.iter();
        let port = words.find_map(|word| {
            word.strip_prefix("--port=")
                .map(String::from)
                .or_else(|| (word == "--port").then(String::new))
        })?;
        let port = if port.is_empty() {
            words.next()?.clone()
        } else {
            port
        };
        port.parse().ok().filter(|port| *port != 0)
    }

    /// Its own folders: its settings, sign-in and transcripts. `variable`
    /// reads the environment, which may put them elsewhere.
    ///
    /// # Errors
    /// The environment names a folder that is no path.
    pub fn folders(
        self,
        home: &FilePath,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<Vec<Root>, Broken> {
        let place = |name: &str, usual: &str| -> Result<FilePath, Broken> {
            match variable(name).filter(|value| !value.is_empty()) {
                Some(path) => FilePath::new(path.trim_end_matches('/')),
                None => FilePath::new(format!("{}/{usual}", home.shown())),
            }
        };
        let own = |path| Root::new(path, Sort::Agent);
        let below = |folder: FilePath| folder.child(b"opencode").map(own);
        Ok(match self {
            Self::Codex => {
                let mut folders = Vec::from([own(place("CODEX_HOME", ".codex")?)]);
                // Some homes of T3's are links into the usual one.
                let usual = own(FilePath::new(format!("{}/.codex", home.shown()))?);
                if !folders.contains(&usual) {
                    folders.push(usual);
                }
                folders
            }
            Self::Claude => {
                let settings = FilePath::new(format!("{}/.claude.json", home.shown()))?;
                Vec::from([
                    own(place("CLAUDE_CONFIG_DIR", ".claude")?),
                    Root::new(settings, Sort::File),
                ])
            }
            Self::Opencode => Vec::from([
                below(place("XDG_CONFIG_HOME", ".config")?)?,
                below(place("XDG_DATA_HOME", ".local/share")?)?,
                below(place("XDG_STATE_HOME", ".local/state")?)?,
            ]),
        })
    }
}
