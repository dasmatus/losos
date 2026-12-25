//! The report the owner read, kept as it was. A problem that happens again
//! changes the next report, so what is sent names the one that was on screen
//! by its digest, and nothing else goes out in its place.

use alloc::{borrow::ToOwned, format, string::String};
use core::fmt::Write as _;
use losos_report::Report;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// A written report and the key it is kept under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    pub report: Report,
}

impl Preview {
    /// 32 hex digits that name this text: title, body and fingerprint.
    #[must_use]
    pub fn digest(&self) -> String {
        let Report {
            title,
            body,
            fingerprint,
        } = &self.report;
        let mut hasher = Sha256::new();
        for part in [title, body, fingerprint] {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part.as_bytes());
        }
        let mut name = String::with_capacity(32);
        for byte in &hasher.finalize()[..16] {
            let _ = write!(name, "{byte:02x}");
        }
        name
    }

    /// Where the report of problem `id` with this digest is kept.
    #[must_use]
    pub fn key(id: &str, digest: &str) -> String {
        format!("report/{id}/{digest}")
    }

    /// The report as it is kept.
    #[must_use]
    pub fn to_kept(&self) -> Value {
        json!({
            "title": self.report.title,
            "body": self.report.body,
            "fingerprint": self.report.fingerprint,
        })
    }

    fn from_kept(kept: &Value) -> Option<Self> {
        let word = |name: &str| kept[name].as_str().map(str::to_owned);
        Some(Self {
            report: Report {
                title: word("title")?,
                body: word("body")?,
                fingerprint: word("fingerprint")?,
            },
        })
    }

    /// The report a send of problem `id` names by `digest`, read with
    /// `kept_at` from where it is kept; `None` when the send names none, or
    /// one that is no longer kept.
    pub fn named_by(
        send: &Value,
        id: &str,
        kept_at: impl Fn(&str) -> Option<Value>,
    ) -> Option<Self> {
        let digest = send["digest"].as_str()?;
        let kept = kept_at(&Self::key(id, digest))?;
        Self::from_kept(&kept).filter(|preview| preview.digest() == digest)
    }

    /// What the owner reads when the report they mean is gone.
    #[must_use]
    pub fn gone() -> &'static str {
        "The report you read is no longer kept. Close it, open it again and read it before you send it."
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    impl Preview {
        fn saying(body: &str) -> Self {
            Self {
                report: Report {
                    title: "eva-sync.service failed".into(),
                    body: body.into(),
                    fingerprint: "0badc0de".into(),
                },
            }
        }
    }

    #[test]
    fn a_send_gets_the_report_that_was_read_and_no_other() {
        let (read, newer) = (Preview::saying("one line"), Preview::saying("two lines"));
        assert_ne!(read.digest(), newer.digest());
        let kept: HashMap<String, Value> = [&read, &newer]
            .map(|preview| {
                (
                    Preview::key("0badc0de", &preview.digest()),
                    preview.to_kept(),
                )
            })
            .into();
        let named =
            |send: &Value, id: &str| Preview::named_by(send, id, |key| kept.get(key).cloned());
        let send = json!({ "note": "", "digest": read.digest() });
        // A newer preview was written since: the older one still goes out.
        assert_eq!(named(&send, "0badc0de"), Some(read));
        assert_eq!(named(&send, "feedface"), None, "another problem's");
        assert_eq!(named(&json!({ "note": "" }), "0badc0de"), None);
        assert_eq!(named(&json!({ "digest": "0" }), "0badc0de"), None);
    }

    #[test]
    fn a_digest_fits_the_page_without_scripts() {
        // The basic plugin takes an id of at most 32 letters and digits.
        let digest = Preview::saying("one line").digest();
        assert_eq!(digest.len(), 32);
        assert!(digest.chars().all(|sign| sign.is_ascii_hexdigit()));
    }

    #[test]
    fn a_changed_report_does_not_answer_to_the_old_digest() {
        let read = Preview::saying("one line");
        let send = json!({ "digest": read.digest() });
        let swapped = Preview::saying("two lines").to_kept();
        let named = Preview::named_by(&send, "0badc0de", |_| Some(swapped.clone()));
        assert_eq!(named, None);
        assert_eq!(Preview::named_by(&send, "0badc0de", |_| None), None);
    }
}
