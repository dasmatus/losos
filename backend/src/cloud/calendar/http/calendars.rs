//! Calendars, subscriptions and imports.

use super::super::{
    calendar, change, create, import, list, publish, read_only, refresh, remove, subscribe, view,
    CalendarError, Subscription, MAX_FILE_BYTES, MAX_JSON,
};
use super::{Call, Routes};
use crate::cloud::dav::read_body;
use actix_web::{web, HttpResponse};
use serde_json::json;

impl Call<'_> {
    /// The calendars themselves, subscriptions and imports.
    pub(super) async fn calendars(
        &self,
        rest: &[&str],
        body: web::Payload,
    ) -> std::result::Result<HttpResponse, web::Payload> {
        let (req, cloud, login) = (self.req, self.cloud, self.login.clone());
        let store = &cloud.store;
        Ok(match (req.method().as_str(), rest) {
            ("GET", ["calendars"]) => {
                Routes::answer_json(list(store, &login).map(|c| json!({ "calendars": c })))
            }
            ("POST", ["calendars"]) => match read_body(body, MAX_JSON).await {
                Ok(b) => Routes::answer_json(
                    Routes::json_body(&b).and_then(|f| create(store, &login, &f)),
                ),
                Err(r) => *r,
            },
            ("PUT", ["calendars", uri]) => match read_body(body, MAX_JSON).await {
                Ok(b) => Routes::answer_json(
                    Routes::json_body(&b).and_then(|f| change(store, &login, uri, &f)),
                ),
                Err(r) => *r,
            },
            ("DELETE", ["calendars", uri]) => {
                Routes::answer_json(remove(store, &login, uri).map(|()| json!({ "removed": uri })))
            }
            ("POST", ["calendars", uri, "publish"]) => {
                Routes::answer_json(publish(store, &login, uri, true))
            }
            ("DELETE", ["calendars", uri, "publish"]) => {
                Routes::answer_json(publish(store, &login, uri, false))
            }
            ("POST", ["calendars", uri, "refresh"]) => {
                let (cloud, uri) = (cloud.clone(), uri.to_string());
                Routes::answer_json(
                    Routes::blocking(move || {
                        let c = calendar(&cloud.store, &login, &uri)?;
                        if !read_only(&cloud.store, c.id()) {
                            return Err(CalendarError::Bad(
                                "only a subscription is read again".into(),
                            ));
                        }
                        let report = refresh(&cloud, &c)?;
                        Ok(json!({ "calendar": view(&cloud.store, &c)?, "report": report }))
                    })
                    .await,
                )
            }
            ("POST", ["subscriptions"]) => match read_body(body, MAX_JSON).await {
                Ok(b) => {
                    let cloud = cloud.clone();
                    Routes::answer_json(
                        Routes::blocking(move || {
                            let s: Subscription = Routes::json_body(&b)?;
                            let (c, report) = subscribe(&cloud, &login, &s)?;
                            Ok(json!({ "calendar": c, "report": report }))
                        })
                        .await,
                    )
                }
                Err(r) => *r,
            },
            ("POST", ["import"]) => match read_body(body, MAX_FILE_BYTES).await {
                Ok(b) => {
                    let q = Routes::query(req);
                    let uri = q.get("calendar").filter(|s| !s.is_empty()).cloned();
                    let name = q.get("name").cloned();
                    Routes::answer_json(
                        import(store, &login, uri.as_deref(), name.as_deref(), &b)
                            .map(|(c, report)| json!({ "calendar": c, "report": report })),
                    )
                }
                Err(r) => *r,
            },
            _ => return Err(body),
        })
    }
}
