//! The unlock choice baked into a medium, and what each way asks of the
//! installer. Both are generic over the Tang server's type, which the
//! caller parses.

use super::Mode;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

/// What the medium was built with.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(tang), copy(fixed), set(tang), new)]
pub struct Preset<Server> {
    /// A fixed way. None (`ask`): the installer decides by itself.
    fixed: Option<Mode>,
    /// A Tang server `URL#THUMBPRINT`, used when the fixed way is Tang.
    tang: Option<Server>,
}

/// What the installer does with the choice.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Plan<Server> {
    /// `Some(true)` is `--tpm`, `Some(false)` is `--no-tpm`.
    explicit_tpm: Option<bool>,
    tang: Vec<Server>,
    tang_edge: bool,
}

impl<Server: Clone> Preset<Server> {
    // A typo must not silently install with the default.
    /// Read the preset from the two environment values. Empty is unset; `ask`
    /// leaves the choice to the installer; no other word is taken.
    ///
    /// # Errors
    /// A value names no way, or `parse` refuses the Tang server.
    pub fn read(
        unlock: Option<&str>,
        tang: Option<&str>,
        parse: impl FnOnce(&str) -> Result<Server, String>,
    ) -> Result<Self, String> {
        let unlock = unlock.map(str::trim).filter(|word| !word.is_empty());
        let tang = tang.map(str::trim).filter(|word| !word.is_empty());
        let fixed = match unlock {
            None | Some("ask") => None,
            Some(word) => Some(Mode::parse(word).ok_or_else(|| {
                format!("LOSOS_UNLOCK={word}: expected ask, tpm, keyfile, tang or tang-edge")
            })?),
        };
        let tang = tang.map(parse).transpose()?;
        if fixed == Some(Mode::Tang) && tang.is_none() {
            return Err("LOSOS_UNLOCK=tang needs LOSOS_UNLOCK_TANG=URL#THUMBPRINT".into());
        }
        Ok(Self { fixed, tang })
    }

    /// The plan for a way. `edge` says the medium names a usable edge.
    ///
    /// # Errors
    /// The way needs an edge or a Tang server the medium does not name.
    pub fn plan(&self, mode: Mode, edge: bool) -> Result<Plan<Server>, String> {
        let tang = match mode {
            Mode::Tang => vec![self
                .tang
                .clone()
                .ok_or("no Tang server was built into this medium")?],
            Mode::TangEdge if !edge => {
                return Err("this medium names no edge, so Tang + edge is not available".into());
            }
            Mode::Tpm | Mode::Keyfile | Mode::TangEdge => Vec::new(),
        };
        Ok(Plan {
            explicit_tpm: Some(mode != Mode::Keyfile),
            tang,
            tang_edge: mode == Mode::TangEdge,
        })
    }
}
