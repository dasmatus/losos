//! The names a zone answers for.

use super::{valid_relative, ZoneNames};

impl ZoneNames {
    /// Leave the HTTPS record off `fqdn`, if it lies strictly inside `zone`.
    pub fn skip_https(&mut self, fqdn: &str, zone: &str) {
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        if let Some(rel) = fqdn.strip_suffix(&format!(".{zone}")) {
            if !rel.is_empty() {
                self.no_https.insert(rel.to_string());
            }
        }
    }

    /// Add `fqdn` if it lies strictly inside `zone`; returns whether it did.
    pub fn add_fqdn(&mut self, fqdn: &str, zone: &str) -> bool {
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        let Some(rel) = fqdn.strip_suffix(&format!(".{zone}")) else {
            return false;
        };
        if rel.is_empty() || !valid_relative(rel) {
            return false;
        }
        self.names.insert(rel.to_string());
        true
    }

    /// Add `fqdn` with a TXT record holding `text` as one character-string;
    /// returns whether it did. Text a master file cannot carry in one
    /// string (over 255 bytes, not printable ASCII) is refused.
    pub fn add_txt(&mut self, fqdn: &str, zone: &str, text: &str) -> bool {
        if text.len() > 255 || !text.bytes().all(|b| (0x20..0x7f).contains(&b)) {
            return false;
        }
        if !self.add_fqdn(fqdn, zone) {
            return false;
        }
        let fqdn = fqdn.trim().trim_end_matches('.').to_ascii_lowercase();
        let rel = fqdn[..fqdn.len() - zone.len() - 1].to_string();
        self.txt.entry(rel).or_default().insert(text.to_string());
        true
    }
}
