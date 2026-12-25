//! A form of the Store: the change it asks of the box, and where the
//! browser goes after it.

use super::flash::Flash;
use super::install::Place;
use super::moment::Expiry;
use super::Asked;
use crate::host::{Answer, Host};
use crate::{encode, web};
use alloc::format;
use alloc::string::{String, ToString};
use losos_page::store_view::StoreView;
use losos_plugin::Response;
use serde_json::{json, Map, Value};

/// A form of a page of the Store, as it was sent.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Change<'f> {
    form: &'f [(String, String)],
    asked: &'f Asked,
    now: u64,
}

impl Change<'_> {
    /// Makes the change and goes back to the page with a word for it.
    pub(crate) fn make(&self, host: &mut dyn Host) -> Response {
        let back = self.asked.view().href();
        let (flash, answer, name) = if let Some(id) = self.field("install") {
            self.install(host, id)
        } else if let Some(id) = self.field("remove") {
            Self::remove(host, id)
        } else if let Some(release) = self.field("remove-app") {
            let body = json!({ "release": release });
            let answer = Self::post(host, "/api/apps/remove", &body);
            (Flash::Remove, answer, release.to_string())
        } else if self.field("share").is_some() {
            return self.share(host);
        } else if let Some(token) = self.field("unshare") {
            Self::unshare(host, token)
        } else {
            return web::see_other(&back);
        };
        Self::back(&back, flash, &answer, &name)
    }

    fn back(to: &str, flash: Flash, answer: &Answer, name: &str) -> Response {
        web::see_other(to).header("set-cookie", &web::flash_cookie(&flash.word(answer, name)))
    }

    fn field(&self, name: &str) -> Option<&str> {
        web::field(self.form, name)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    }

    fn post(host: &mut dyn Host, route: &str, body: &Value) -> Answer {
        host.call(
            "POST",
            route,
            Some("application/json"),
            body.to_string().as_bytes(),
        )
    }

    /// An install, with what its dialog asked. The box answers with the
    /// name; a refusal has none, so the form carries it too.
    fn install(&self, host: &mut dyn Host, id: &str) -> (Flash, Answer, String) {
        let mut body = json!({ "itemId": id, "target": "box" });
        if self.field("kind") == Some("service") {
            body["runAs"] = self.field("runAs").unwrap_or("notshared").into();
            body["values"] = self.values();
        } else if let Some(slug) = self
            .field("place")
            .filter(|place| *place != Place::Everyone.word())
        {
            body["target"] = "assistant".into();
            body["assistantSlug"] = slug.into();
        }
        let answer = Self::post(host, "/api/store/install", &body);
        let name = answer.json()["name"]
            .as_str()
            .or_else(|| self.field("title"))
            .unwrap_or(id)
            .to_string();
        (Flash::Install, answer, name)
    }

    /// A service's settings, each key with the value beside it, and its
    /// name on this box.
    fn values(&self) -> Value {
        let every = |name: &'static str| {
            self.form
                .iter()
                .filter(move |(key, _)| key == name)
                .map(|(_, value)| value.trim())
        };
        let mut values: Map<String, Value> = every("key")
            .zip(every("value"))
            .filter(|(key, _)| !key.is_empty())
            .map(|(key, value)| (key.to_string(), value.into()))
            .collect();
        if let Some(name) = self.field("name") {
            values.insert("release".to_string(), name.into());
        }
        Value::Object(values)
    }

    /// Takes a record away; its name is read first, for the word after.
    fn remove(host: &mut dyn Host, id: &str) -> (Flash, Answer, String) {
        let name = host
            .get("/api/store/installed")
            .and_then(|list| {
                let record = list["items"]
                    .as_array()?
                    .iter()
                    .find(|record| record["id"] == id)?;
                record["name"].as_str().map(str::to_string)
            })
            .unwrap_or_else(|| id.to_string());
        let route = format!("/api/store/installed/{}", encode(id));
        (Flash::Remove, host.call("DELETE", &route, None, &[]), name)
    }

    /// Shares a config, then opens the share, which has the address to
    /// hand over.
    fn share(&self, host: &mut dyn Host) -> Response {
        let config = self.field("config").unwrap_or_default();
        let body = if self.field("mode") == Some("repos") {
            json!({ "itemId": config, "mode": "repos", "repoUrl": self.field("repo") })
        } else {
            let ends = Expiry::named(self.field("expiry")).after(self.now);
            json!({ "itemId": config, "mode": "link", "expiresAt": ends })
        };
        let answer = Self::post(host, "/api/store/share", &body);
        let page = StoreView::Sharing.href();
        let to = answer.json()["token"]
            .as_str()
            .filter(|_| answer.ok())
            .map_or_else(
                || page.clone(),
                |token| format!("{page}&open={}", encode(token)),
            );
        Self::back(&to, Flash::Share, &answer, config)
    }

    fn unshare(host: &mut dyn Host, token: &str) -> (Flash, Answer, String) {
        let route = format!("/api/store/share/{}", encode(token));
        let name = host
            .get(&route)
            .and_then(|share| share["item"]["name"].as_str().map(str::to_string))
            .unwrap_or_default();
        (Flash::Unshare, host.call("DELETE", &route, None, &[]), name)
    }
}
