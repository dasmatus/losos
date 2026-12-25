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
    let named = |send: &Value, id: &str| Preview::named_by(send, id, |key| kept.get(key).cloned());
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
