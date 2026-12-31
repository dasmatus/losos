//! Diagrams packed and unpacked for the page, which has no xz of its own:
//! `POST files/pack` for one that is downloaded or that has pictures only
//! the page holds, `POST files/unpack` for a `.canvasx` opened from a
//! computer, and the text of a packed file for `GET files/content?unpack=1`.

use super::packing::Packing;
use super::pictures::Pictures;
use super::{error, ok, store_error, Call};
use crate::cloud::dav::{quoted, read_body};
use crate::cloud::store::{Entry, StoreError};
use crate::cloud::Cloud;
use crate::office::archive::{unpack, unpack_full, Kind, MAX_PACKED};
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpResponse};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use losos_office_core::package::PackageLimits;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// A diagram to pack: the packed file's name, its JSON Canvas, the packed
/// file in LosOS Cloud it was opened from, and the pictures the page holds.
#[derive(Deserialize)]
struct Loose {
    name: String,
    document: String,
    from: Option<String>,
    #[serde(default)]
    media: Vec<Picture>,
}

/// A picture inside a packed document, in base64.
#[derive(Serialize, Deserialize)]
struct Picture {
    name: String,
    #[serde(default)]
    mime: String,
    data: String,
}

/// A packed document, open.
#[derive(Serialize)]
struct Open {
    document: String,
    media: Vec<Picture>,
}

impl Loose {
    /// The largest request: the document and its pictures in base64.
    const fn longest() -> usize {
        PackageLimits::document(Kind::Canvas) * 2 + PackageLimits::packed() / 3 * 4
    }

    fn pack(self, cloud: Arc<Cloud>, login: String) -> Result<Vec<u8>, Packing> {
        let Some((stem, Kind::Canvas)) = Packing::named(&self.name) else {
            return Err(Packing::BadName);
        };
        if Packing::is_too_large(Kind::Canvas, self.document.len() as u64) {
            return Err(Packing::TooLarge);
        }
        let sent = self
            .media
            .into_iter()
            .filter_map(|one| Some((one.name, STANDARD.decode(one.data).ok()?)))
            .collect();
        Pictures::new(cloud, login, self.from)
            .with_sent(sent)
            .pack(&stem, &self.document)
            .map_err(|why| Packing::Refused(why.to_string()))
    }
}

impl Open {
    fn of(packed: &[u8]) -> Result<Self, Packing> {
        let (package, manifest) =
            unpack_full(packed).map_err(|why| Packing::Refused(why.to_string()))?;
        let mime = |name: &str| {
            let listed = manifest.media().iter().find(|media| media.name() == name);
            listed.map(|media| media.mime().clone()).unwrap_or_default()
        };
        let media = package
            .media()
            .iter()
            .map(|(name, bytes)| Picture {
                name: name.clone(),
                mime: mime(name),
                data: STANDARD.encode(bytes),
            })
            .collect();
        Ok(Self {
            document: package.into_document(),
            media,
        })
    }
}

impl Call<'_> {
    /// The service itself, for work that outlives this call's borrow.
    pub(super) fn shared(&self) -> Arc<Cloud> {
        self.cloud.clone()
    }

    /// `files/pack` and `files/unpack`.
    pub(super) async fn parcel(
        &self,
        segs: &[&str],
        body: web::Payload,
    ) -> Result<HttpResponse, web::Payload> {
        let answer = match (self.method, segs) {
            ("POST", ["files", "pack"]) => self.packed(body).await,
            ("POST", ["files", "unpack"]) => Self::opened(body).await,
            _ => return Err(body),
        };
        Ok(answer.unwrap_or_else(|refused| *refused))
    }

    async fn packed(&self, body: web::Payload) -> Result<HttpResponse, Box<HttpResponse>> {
        let bytes = read_body(body, Loose::longest()).await?;
        let (cloud, login) = (self.shared(), self.login.to_owned());
        let packed = web::block(move || match serde_json::from_slice::<Loose>(&bytes) {
            Ok(loose) => loose.pack(cloud, login),
            Err(why) => Err(Packing::Refused(why.to_string())),
        })
        .await
        .unwrap_or(Err(Packing::Stopped))
        .map_err(|why| Box::new(why.answer()))?;
        Ok(HttpResponse::Ok()
            .content_type(Kind::Canvas.mimetype())
            .insert_header((header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
            .body(packed))
    }

    async fn opened(body: web::Payload) -> Result<HttpResponse, Box<HttpResponse>> {
        let bytes = read_body(body, MAX_PACKED).await?;
        web::block(move || Open::of(&bytes))
            .await
            .unwrap_or(Err(Packing::Stopped))
            .map(ok)
            .map_err(|why| Box::new(why.answer()))
    }

    /// The text of the packed file `entry`, under the file's own `ETag`.
    pub(super) async fn unpacked(&self, entry: &Entry) -> HttpResponse {
        let disk = self.cloud.store.disk_path(self.login, entry.path());
        let text = web::block(move || {
            let raw = std::fs::read(disk)?;
            Ok::<_, std::io::Error>(unpack(&raw).map(|package| package.into_document()))
        })
        .await;
        match text {
            Ok(Ok(Ok(document))) => HttpResponse::Ok()
                .content_type("text/plain; charset=utf-8")
                .insert_header((header::ETAG, quoted(entry.etag())))
                .insert_header((header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
                .insert_header((
                    header::CONTENT_SECURITY_POLICY,
                    "default-src 'none'; sandbox",
                ))
                .body(document),
            Ok(Ok(Err(why))) => error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "badPackage",
                &why.to_string(),
            ),
            Ok(Err(why)) => store_error(&StoreError::from(why)),
            Err(_) => Packing::Stopped.answer(),
        }
    }
}
