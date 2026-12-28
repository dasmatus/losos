//! The box's own TLS on its public names. modules/public-tls.nix writes two
//! files: the names the box ends TLS for itself, and what its hourly look at
//! each from outside found. `GET /api/edge` carries both as `publicTls`.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_edge_path::dns_label;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a look at one public name from outside found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TlsSeen {
    /// The box's own certificate answered: the edge passes TLS through.
    Ok,
    /// Nothing answered, or not with TLS.
    Unreachable,
    /// A certificate the box did not make: something between the visitor
    /// and the box ends its TLS.
    Foreign,
}

/// `publicTls` in `GET /api/edge`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "camelCase")]
pub struct PublicTls {
    /// The names this box ends TLS for itself. `None`: the edge still ends
    /// it for every name (no certificate yet, or passthrough is off).
    own: Option<Vec<String>>,
    /// When the last look from outside ran (RFC 3339), if one has.
    checked_at: Option<String>,
    /// What it found, by name.
    seen: BTreeMap<String, TlsSeen>,
}

impl PublicTls {
    /// From the two files' bodies (`None`: no such file). Names that are not
    /// DNS names, verdicts this build does not know and a probe that is not
    /// JSON are left out rather than failing the whole status.
    #[must_use]
    pub fn from_files(ready: Option<&str>, probe: Option<&str>) -> Self {
        let own = ready.map(|body| {
            body.lines()
                .map(str::trim)
                .filter(|name| Self::public_name(name))
                .map(str::to_string)
                .collect()
        });
        let probe: Option<Value> = probe.and_then(|body| serde_json::from_str(body).ok());
        let checked_at = probe
            .as_ref()
            .and_then(|probe| probe["checkedAt"].as_str())
            .map(str::to_string);
        let names = probe.as_ref().and_then(|probe| probe["names"].as_object());
        let seen = names
            .into_iter()
            .flatten()
            .filter(|(name, _)| Self::public_name(name))
            .filter_map(|(name, verdict)| {
                let verdict = serde_json::from_value::<TlsSeen>(verdict.clone()).ok()?;
                Some((name.clone(), verdict))
            })
            .collect();
        PublicTls {
            own,
            checked_at,
            seen,
        }
    }

    /// A lowercase DNS name of two labels or more.
    fn public_name(name: &str) -> bool {
        name.len() <= 253 && name.contains('.') && name.split('.').all(dns_label)
    }
}
