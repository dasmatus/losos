use std::sync::Arc;

use serde_json::{json, Value};

use super::App;
use crate::envelope::{Answer, Transport};
use crate::problem::Result;
use crate::tui::form::{SettingKey, SettingValue};
use crate::vault::{HostKind, HostRecord};

/// A box that has settings, and answers `optionsList` as it is told.
struct Options(Value);

impl Options {
    fn refused(status: u16, why: &str) -> Value {
        json!({ "data": null, "errors": [
            { "message": why, "extensions": { "status": status } }] })
    }

    fn listed(options: &Value) -> Value {
        json!({ "data": { "optionsList": options } })
    }

    /// The screen once it has read this box.
    fn opened(self) -> App {
        let host = HostRecord::build()
            .url("https://mattbox.local".into())
            .kind(HostKind::Box)
            .fingerprint(String::new())
            .public_key(String::new())
            .token(String::new())
            .key_fingerprint(String::new())
            .tls_pin(None)
            .edge_url(None)
            .access_token(None)
            .refresh_token(None)
            .expires_at(None)
            .done();
        let mut app = App::new(host, Arc::new(self));
        app.boot();
        app.settle();
        app
    }
}

impl Transport for Options {
    fn request(&self, _: &str, _: &str, body: Value) -> Result<Answer> {
        let document = body["query"].as_str().unwrap_or_default();
        let body = if document.contains("optionsList") {
            self.0.clone()
        } else if document.contains("settings {") {
            json!({ "data": { "settings": {
                "sharingMyStorage": false, "hostName": "mattbox", "gpuEnable": false,
                "proxyEnable": false, "clusterEnable": false, "shareCompute": false,
                "computeWindowStart": "23:00", "computeWindowEnd": "07:00",
                "hardeningMalloc": false, "hardeningNosmt": false,
                "hardeningUsbguard": false } } })
        } else {
            json!({ "data": { "other": {} } })
        };
        Ok(Answer::build().status(200).body(body).sealed(true).done())
    }
}

#[test]
fn a_form_without_the_boxs_other_lines_never_applies() {
    for (answer, said) in [
        (Options::refused(503, "the box is busy"), "the box is busy"),
        (Options::listed(&json!({ "available": true })), "options"),
        (
            Options::listed(&json!({ "available": true, "options": [] })),
            "stray",
        ),
    ] {
        let mut app = Options(answer).opened();
        let why = app.form.load_error().clone().unwrap_or_default();
        assert!(why.contains(said), "{why}");
        assert!(!app.form.ready());
        app.form
            .set(SettingKey::GpuEnable, SettingValue::Bool(true));
        assert_eq!(app.form.apply_body(), None);
    }
}

#[test]
fn the_other_lines_stay_in_what_apply_writes() {
    let options = json!({ "available": true, "options": [],
        "stray": [{ "key": "old.name", "value": "3" }] });
    let app = Options(Options::listed(&options)).opened();
    assert_eq!(*app.form.load_error(), None);
    let body = app.form.apply_body().unwrap();
    assert!(body.contains("losos.old.name = 3;"), "{body}");
}

#[test]
fn a_box_that_keeps_no_option_document_still_opens_the_form() {
    let app = Options(Options::listed(&json!({ "available": false }))).opened();
    assert_eq!(*app.form.load_error(), None);
    assert!(app.form.ready());
}

#[test]
fn someone_who_may_not_read_the_options_still_sees_the_settings() {
    let app = Options(Options::refused(403, "your account cannot use this")).opened();
    assert_eq!(*app.form.load_error(), None);
    let saved = app.form.saved().as_ref().unwrap();
    assert_eq!(*saved.host_name(), "mattbox");
}
