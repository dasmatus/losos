//! What `lsblk` and `wipefs` say about the disks.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// One block device as `lsblk --json --bytes --paths` reports it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(
    get,
    set(kind, size, rm, ro, tran, fstype, pttype, mountpoints, children),
    with(path, kind, size, tran, fstype, mountpoints)
)]
pub struct Probe {
    /// `/dev/sda`.
    #[serde(rename = "name")]
    path: String,
    /// `disk`, `part`, `loop` and so on.
    #[serde(rename = "type", default)]
    kind: String,
    /// In bytes.
    #[serde(default, deserialize_with = "Probe::number")]
    size: u64,
    /// Removable.
    #[serde(default, deserialize_with = "Probe::flag")]
    rm: bool,
    /// Read-only.
    #[serde(default, deserialize_with = "Probe::flag")]
    ro: bool,
    /// How it is connected, `None` where lsblk names nothing (virtio).
    #[serde(default)]
    tran: Option<String>,
    /// The filesystem or other signature on it.
    #[serde(default)]
    fstype: Option<String>,
    /// The kind of its partition table.
    #[serde(default)]
    pttype: Option<String>,
    /// Where it is mounted.
    #[serde(default)]
    mountpoints: Vec<Option<String>>,
    /// The maker's name for it.
    #[serde(default)]
    model: Option<String>,
    /// Its serial number.
    #[serde(default)]
    serial: Option<String>,
    /// Its partitions and what is on them.
    #[serde(default)]
    children: Vec<Probe>,
}

#[derive(Deserialize)]
struct Lsblk {
    #[serde(default)]
    blockdevices: Vec<Probe>,
}

impl Probe {
    /// The arguments lsblk is given; [`Probe::parse_all`] reads its answer.
    #[must_use]
    pub fn lsblk_args() -> &'static [&'static str] {
        &[
            "--json",
            "--bytes",
            "--paths",
            "--output",
            "NAME,TYPE,SIZE,RM,RO,TRAN,FSTYPE,PTTYPE,MOUNTPOINTS,MODEL,SERIAL",
        ]
    }

    /// Every block device in lsblk's answer.
    ///
    /// # Errors
    /// When the answer is not lsblk's JSON.
    pub fn parse_all(json: &str) -> anyhow::Result<Vec<Probe>> {
        let out: Lsblk = serde_json::from_str(json).map_err(anyhow::Error::new)?;
        Ok(out.blockdevices)
    }

    /// The first mount point on the disk or anything under it.
    pub(super) fn mounted(&self) -> Option<&str> {
        self.mountpoints
            .iter()
            .flatten()
            .map(String::as_str)
            .find(|at| !at.is_empty())
            .or_else(|| self.children.iter().find_map(Probe::mounted))
    }

    /// lsblk prints booleans as `true`/`false` in new versions and
    /// `"1"`/`"0"` (or `1`/`0`) in older ones.
    fn flag<'de, D: Deserializer<'de>>(from: D) -> Result<bool, D::Error> {
        Ok(match Value::deserialize(from)? {
            Value::Bool(on) => on,
            Value::Number(number) => number.as_u64() == Some(1),
            Value::String(text) => text == "1" || text == "true",
            _ => false,
        })
    }

    /// Sizes are numbers with `--bytes`, but some versions quote them.
    fn number<'de, D: Deserializer<'de>>(from: D) -> Result<u64, D::Error> {
        Ok(match Value::deserialize(from)? {
            Value::Number(number) => number.as_u64().unwrap_or(0),
            Value::String(text) => text.parse().unwrap_or(0),
            _ => 0,
        })
    }
}

/// What `wipefs --no-act --json <disk>` answers.
#[derive(Deserialize)]
pub struct Signatures {
    #[serde(default)]
    signatures: Vec<Signature>,
}

#[derive(Deserialize)]
struct Signature {
    #[serde(default)]
    r#type: Option<String>,
}

impl Signatures {
    /// The signature types found. For a disk with none wipefs prints
    /// nothing at all, which is also an empty list.
    ///
    /// # Errors
    /// When the answer is not wipefs's JSON.
    pub fn parse(json: &str) -> anyhow::Result<Vec<String>> {
        if json.trim().is_empty() {
            return Ok(Vec::new());
        }
        let out: Signatures = serde_json::from_str(json).map_err(anyhow::Error::new)?;
        Ok(out
            .signatures
            .into_iter()
            .map(|found| found.r#type.unwrap_or_else(|| "unknown".to_string()))
            .collect())
    }
}
