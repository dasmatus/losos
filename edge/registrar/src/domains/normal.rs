//! A domain as it is written, checked.

use super::{DomainError, DomainsOpts};

/// A domain as it is written, checked.
pub struct Normal;

impl Normal {
    /// Lowercase, strip one trailing dot, and check `raw` is a hostname a
    /// stranger may route here.
    ///
    /// # Errors
    /// A sentence for the owner.
    pub fn normalize_domain(raw: &str, opts: &DomainsOpts) -> Result<String, DomainError> {
        let s = raw.trim().to_ascii_lowercase();
        let s = s.strip_suffix('.').unwrap_or(&s).to_string();
        if s.is_empty() {
            return Err(DomainError::Invalid("type a domain name"));
        }
        if !s.is_ascii() {
            return Err(DomainError::Invalid(
                "write an internationalised name in its xn-- form",
            ));
        }
        if s.len() > 253 {
            return Err(DomainError::Invalid(
                "that name is longer than 253 characters",
            ));
        }
        let labels: Vec<&str> = s.split('.').collect();
        if labels.len() < 2 {
            return Err(DomainError::Invalid(
                "use a full domain name, such as cloud.example.org",
            ));
        }
        for label in &labels {
            let ok = !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
            if !ok {
                return Err(DomainError::Invalid(
                    "a domain name has only letters, digits, hyphens and dots",
                ));
            }
        }
        if labels
            .last()
            .is_some_and(|tld| tld.bytes().all(|b| b.is_ascii_digit()))
        {
            return Err(DomainError::Invalid("an IP address is not a domain name"));
        }
        for own in [&opts.public_domain, &opts.zone] {
            if !own.is_empty() && (s == **own || s.ends_with(&format!(".{own}"))) {
                return Err(DomainError::Invalid(
                    "that name belongs to the edge; use a domain of your own",
                ));
            }
        }
        Ok(s)
    }
}
