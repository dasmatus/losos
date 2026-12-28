//! The settings as the lines of `overrides.nix`.

use super::OWNED;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use serde_json::Value;

/// The settings as the lines of `overrides.nix`.
pub struct NixText;

impl NixText {
    /// lib/api.ts's nixString.
    #[must_use]
    pub fn nix_string(value: &str) -> String {
        format!(
            "\"{}\"",
            value
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
                .replace("${", "\\${")
        )
    }

    /// Every line beyond the eleven the box's file has now, as the options
    /// document lists them (use-settings-form.ts's extrasOf).
    #[must_use]
    pub fn extras_of(options: &Value) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let owned = |name: &str| OWNED.iter().any(|(n, _, _)| *n == name);
        for o in options["options"].as_array().into_iter().flatten() {
            if let (Some(name), Some(set)) = (o["name"].as_str(), o["set"].as_str()) {
                if !owned(name) {
                    out.push((name.to_string(), set.to_string()));
                }
            }
        }
        for s in options["stray"].as_array().into_iter().flatten() {
            if let (Some(key), Some(value)) = (s["key"].as_str(), s["value"].as_str()) {
                out.retain(|(k, _)| k != key);
                out.push((key.to_string(), value.to_string()));
            }
        }
        out.retain(|(k, _)| !owned(k));
        out.sort();
        out
    }

    /// The file: `settings` is `GET /api/settings` with the form's changes in.
    #[must_use]
    pub fn overrides_nix(settings: &Value, extras: &[(String, String)]) -> String {
        let mut lines = vec!["{ ... }:".to_string(), "{".to_string()];
        for (name, key, string) in OWNED {
            let value = if *string {
                Self::nix_string(settings[*key].as_str().unwrap_or_default())
            } else {
                settings[*key].as_bool().unwrap_or(false).to_string()
            };
            lines.push(format!("  losos.{name} = {value};"));
        }
        for (name, value) in extras {
            lines.push(format!("  losos.{name} = {value};"));
        }
        lines.push("}".to_string());
        lines.push(String::new());
        lines.join("\n")
    }
}
