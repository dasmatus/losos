//! Office documents in LosOS Cloud: native LosOS Office capabilities and
//! open/import routing.
//!
//! Collabora/WOPI integration has been removed. `POST /cloud/api/office/open`
//! resolves how a file should be handled by native LosOS Office (native open,
//! import to native, or view/unsupported). The web app opens
//! `.md/.paper/.slides/.tmplt` directly; legacy formats are imported into
//! native formats.

use crate::cloud::auth::Who;
use crate::cloud::store::{self, Entry, StoreError as CloudError};
use crate::cloud::Cloud;
use crate::office::actix::{extensions_answer, open_answer, Sessions};
use crate::office::import::{self, CreateError, ImportError, MAX_MDX};
use crate::office::store::{valid_name, CreateMode, FileInfo, OfficeStore, StoreError};
use crate::office::Person;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse, Scope};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

/// A create request carries up to 64 MiB of pictures, about 86 MiB of base64,
/// plus the 1 MiB body. The normal cloud JSON limit is one megabyte, so this
/// route reads its own body with a bound that matches the import caps instead
/// of loosening the whole API.
const MAX_CREATE_JSON: usize = 96 * 1024 * 1024;

pub(crate) fn import_error(e: ImportError) -> HttpResponse {
    let status = match e {
        ImportError::PackageTooLarge
        | ImportError::TooManyEntries
        | ImportError::PartTooLarge(_)
        | ImportError::MediaTooLarge(_)
        | ImportError::MediaTotalTooLarge
        | ImportError::ExpandsTooFar
        | ImportError::SuspiciousRatio(_)
        | ImportError::HtmlTooLarge
        | ImportError::BodyTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        ImportError::Unsupported(_)
        | ImportError::InvalidMediaName(_)
        | ImportError::InvalidMedia(_)
        | ImportError::EmptyBody
        | ImportError::RawMarkup
        | ImportError::LossyNotice
        | ImportError::BadPackage(_)
        | ImportError::BadPart(_)
        | ImportError::MissingPart(_) => StatusCode::BAD_REQUEST,
    };
    HttpResponse::build(status).json(serde_json::json!({ "error": e.to_string() }))
}

pub(crate) fn create_error(e: CreateError) -> HttpResponse {
    match e {
        CreateError::Import(e) => import_error(e),
        CreateError::Store(StoreError::NotFound | StoreError::Forbidden) => {
            HttpResponse::NotFound().json(serde_json::json!({"error":"notFound"}))
        }
        CreateError::Store(StoreError::Exists) => {
            HttpResponse::Conflict().json(serde_json::json!({"error":"exists"}))
        }
        CreateError::Store(StoreError::InvalidName) => {
            HttpResponse::BadRequest().json(serde_json::json!({"error":"invalidName"}))
        }
        CreateError::Store(e) => {
            tracing::warn!(error=%e, "office import create failed");
            HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
        }
        CreateError::Archive(e) => {
            tracing::warn!(error=%e, "office import pack failed");
            HttpResponse::BadRequest().json(serde_json::json!({"error":"invalidName"}))
        }
    }
}

pub struct CloudFiles {
    pub cloud: Arc<Cloud>,
}

fn office_error(e: CloudError) -> StoreError {
    match e {
        CloudError::NotFound | CloudError::Conflict => StoreError::NotFound,
        CloudError::Exists => StoreError::Exists,
        CloudError::BadName | CloudError::Loop => StoreError::InvalidName,
        CloudError::Precondition => StoreError::Forbidden,
        e => StoreError::Io(e.to_string()),
    }
}

fn info(e: &Entry) -> FileInfo {
    FileInfo {
        name: e.name.clone(),
        size: e.size,
        version: e.etag.clone(),
        modified: UNIX_EPOCH + Duration::from_secs(e.mtime.max(0) as u64),
        owner: e.owner.clone(),
        writable: true,
    }
}

impl CloudFiles {
    fn file(&self, user: &str, file_id: &str) -> Result<Entry, StoreError> {
        let id: i64 = file_id.parse().map_err(|_| StoreError::NotFound)?;
        let e = self.cloud.store.by_id(user, id).map_err(office_error)?;
        if e.dir {
            return Err(StoreError::NotFound);
        }
        Ok(e)
    }

    fn written(&self, user: &str, e: &Entry) -> (String, FileInfo) {
        self.cloud.changed(user, e);
        (e.id.to_string(), info(e))
    }
}

fn numbered(name: &str, n: u32) -> String {
    match name.rfind('.') {
        Some(dot) if dot > 0 => format!("{} ({n}){}", &name[..dot], &name[dot..]),
        _ => format!("{name} ({n})"),
    }
}

impl OfficeStore for CloudFiles {
    fn stat(&self, user: &str, file_id: &str) -> Result<FileInfo, StoreError> {
        Ok(info(&self.file(user, file_id)?))
    }

    fn read(&self, user: &str, file_id: &str) -> Result<Vec<u8>, StoreError> {
        let e = self.file(user, file_id)?;
        self.cloud
            .store
            .read_bytes(user, &e.path)
            .map_err(office_error)
    }

    fn write(&self, user: &str, file_id: &str, bytes: &[u8]) -> Result<FileInfo, StoreError> {
        let e = self.file(user, file_id)?;
        let w = self
            .cloud
            .store
            .write_bytes(user, &e.path, bytes)
            .map_err(office_error)?;
        Ok(self.written(user, &w.entry).1)
    }

    fn create(
        &self,
        user: &str,
        beside: &str,
        name: &str,
        bytes: &[u8],
        mode: CreateMode,
    ) -> Result<(String, FileInfo), StoreError> {
        if !valid_name(name) || !store::valid_name(name) {
            return Err(StoreError::InvalidName);
        }
        let dir = store::parent_of(&self.file(user, beside)?.path)
            .unwrap_or_default()
            .to_owned();
        let taken = |path: &str| self.cloud.store.stat(user, path).is_ok();
        let mut path = store::join(&dir, name);
        match mode {
            CreateMode::Overwrite => {}
            CreateMode::Exact if taken(&path) => return Err(StoreError::Exists),
            CreateMode::Exact => {}
            CreateMode::Unique => {
                let mut n = 2;
                while taken(&path) {
                    path = store::join(&dir, &numbered(name, n));
                    n += 1;
                }
            }
        }
        let w = self
            .cloud
            .store
            .write_bytes(user, &path, bytes)
            .map_err(office_error)?;
        Ok(self.written(user, &w.entry))
    }

    /// A file in the folder of `beside`, named by a plain relative path (no
    /// `..`, not absolute); `relative` is joined onto that folder with
    /// [`store::join`].
    fn read_beside(&self, user: &str, beside: &str, relative: &str) -> Result<Vec<u8>, StoreError> {
        if relative.is_empty()
            || relative.starts_with('/')
            || relative.split('/').any(|component| component == "..")
        {
            return Err(StoreError::InvalidName);
        }
        let e = self.file(user, beside)?;
        let dir = store::parent_of(&e.path).unwrap_or_default();
        let path = store::join(dir, relative);
        self.cloud
            .store
            .read_bytes(user, &path)
            .map_err(office_error)
    }

    fn rename(
        &self,
        user: &str,
        file_id: &str,
        new_name: &str,
    ) -> Result<(String, FileInfo), StoreError> {
        if !valid_name(new_name) || !store::valid_name(new_name) {
            return Err(StoreError::InvalidName);
        }
        let e = self.file(user, file_id)?;
        let to = store::join(store::parent_of(&e.path).unwrap_or_default(), new_name);
        let w = self
            .cloud
            .store
            .rename(user, &e.path, &to, false)
            .map_err(office_error)?;
        Ok(self.written(user, &w.entry))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OpenBody {
    file_id: String,
}

fn person(who: &Who) -> Person {
    Person {
        login: who.login.clone(),
        display_name: if who.name.is_empty() {
            who.login.clone()
        } else {
            who.name.clone()
        },
    }
}

async fn open(
    req: HttpRequest,
    who: Who,
    body: web::Json<OpenBody>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            actix_web::http::StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    open_answer(
        person(&who),
        body.into_inner().file_id,
        sessions.into_inner(),
    )
    .await
}

async fn extensions(_who: Who, sessions: web::Data<Sessions>) -> HttpResponse {
    extensions_answer(sessions.into_inner()).await
}

/// The single-call import older clients still send: `{fileId}` alone. The
/// web app uses the two-step prepare/create flow, but a bookmarked or cached
/// page keeps working and gets a best-effort native copy.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportBody {
    file_id: String,
}

fn escape_mdx(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn extract_text(name: &str, bytes: &[u8]) -> String {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if matches!(ext.as_str(), "txt" | "csv" | "md" | "markdown") {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    if let Ok(mut zip) = zip::ZipArchive::new(std::io::Cursor::new(bytes)) {
        let mut out = String::new();
        let targets: &[&str] = match ext.as_str() {
            "odt" | "odp" | "ods" => &["content.xml"],
            "docx" => &["word/document.xml"],
            "pptx" => &[
                "ppt/slides/slide1.xml",
                "ppt/slides/slide2.xml",
                "ppt/slides/slide3.xml",
            ],
            "xlsx" => &["xl/sharedStrings.xml"],
            _ => &[],
        };
        for target in targets {
            if let Ok(mut f) = zip.by_name(target) {
                let mut xml = String::new();
                if std::io::Read::read_to_string(&mut f, &mut xml).is_ok() {
                    // Very rough text extraction: strip tags, collapse whitespace.
                    let mut text = String::with_capacity(xml.len() / 2);
                    let mut in_tag = false;
                    for c in xml.chars() {
                        match c {
                            '<' => in_tag = true,
                            '>' => {
                                in_tag = false;
                                text.push(' ');
                            }
                            _ if !in_tag => text.push(c),
                            _ => {}
                        }
                    }
                    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !collapsed.is_empty() {
                        if !out.is_empty() {
                            out.push_str("\n\n");
                        }
                        out.push_str(&collapsed);
                    }
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    format!("Imported from {name}. Formatting was not preserved.")
}

fn native_body(name: &str, text: &str, target: &str) -> (String, String) {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let safe = escape_mdx(text);
    let title = escape_mdx(stem);
    if target == "slides" {
        (format!("{stem}.slides"), format!("# {title}\n\n{safe}\n"))
    } else {
        (format!("{stem}.paper"), format!("# {title}\n\n{safe}\n"))
    }
}

async fn import_legacy(
    req: HttpRequest,
    who: Who,
    body: web::Json<ImportBody>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            actix_web::http::StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let file_id = body.into_inner().file_id;
    let result = web::block(move || -> Result<serde_json::Value, StoreError> {
        let info = sessions.store.stat(&login, &file_id)?;
        let bytes = sessions.store.read(&login, &file_id)?;
        let text = extract_text(&info.name, &bytes);
        let ext = crate::office::extension(&info.name).unwrap_or_default();
        let target = sessions
            .capabilities
            .action(&ext)
            .and_then(|a| a.import_target)
            .unwrap_or("paper");
        let (new_name, body) = native_body(&info.name, &text, target);
        let (id, info) = sessions.store.create(
            &login,
            &file_id,
            &new_name,
            body.as_bytes(),
            CreateMode::Unique,
        )?;
        Ok(serde_json::json!({ "id": id.parse::<i64>().unwrap_or(0), "name": info.name, "kind": target }))
    })
    .await;
    match result {
        Ok(Ok(v)) => HttpResponse::Ok().json(v),
        Ok(Err(StoreError::NotFound | StoreError::Forbidden)) => {
            HttpResponse::NotFound().json(serde_json::json!({"error":"notFound"}))
        }
        Ok(Err(e)) => {
            tracing::warn!(error=%e, "office import failed");
            HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
        }
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateBody {
    file_id: String,
    body: String,
    #[serde(default)]
    media: BTreeMap<String, String>,
}

async fn prepare(
    req: HttpRequest,
    who: Who,
    body: web::Json<OpenBody>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let file_id = body.into_inner().file_id;
    let result = web::block(move || -> Result<serde_json::Value, CreateError> {
        let info = sessions.store.stat(&login, &file_id)?;
        let bytes = sessions.store.read(&login, &file_id)?;
        let prepared = import::prepare_office_import(&info.name, &bytes)?;
        Ok(serde_json::json!({
            "html": prepared.html,
            "name": prepared.name,
            "target": prepared.target,
        }))
    })
    .await;
    match result {
        Ok(Ok(v)) => HttpResponse::Ok().json(v),
        Ok(Err(e)) => create_error(e),
        Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"})),
    }
}

async fn create(
    req: HttpRequest,
    who: Who,
    body: web::Payload,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    let bytes = match crate::cloud::dav::read_body(body, MAX_CREATE_JSON).await {
        Ok(bytes) => bytes,
        Err(response) => return response,
    };
    let input: CreateBody = match serde_json::from_slice(&bytes) {
        Ok(input) => input,
        Err(e) => {
            return HttpResponse::BadRequest().json(serde_json::json!({ "error": e.to_string() }))
        }
    };
    if input.body.len() > MAX_MDX {
        return import_error(ImportError::BodyTooLarge);
    }
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let result = web::block(move || -> Result<serde_json::Value, CreateError> {
        let info = sessions.store.stat(&login, &input.file_id)?;
        let (id, name) = import::create_imported(
            sessions.store.as_ref(),
            &login,
            &input.file_id,
            &info.name,
            &input.body,
            &input.media,
        )?;
        let ext = crate::office::extension(&info.name).unwrap_or_default();
        let target = sessions
            .capabilities
            .action(&ext)
            .and_then(|a| a.import_target)
            .unwrap_or("paper");
        Ok(serde_json::json!({ "id": id, "name": name, "kind": target }))
    })
    .await;
    match result {
        Ok(Ok(v)) => HttpResponse::Ok().json(v),
        Ok(Err(e)) => create_error(e),
        Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"})),
    }
}

/// `/cloud/api/office`. Needs `web::Data<Sessions>`.
pub fn scope() -> Scope {
    web::scope("/cloud/api/office")
        .route("/open", web::post().to(open))
        .route("/extensions", web::get().to(extensions))
        .route("/import", web::post().to(import_legacy))
        .route("/import/prepare", web::post().to(prepare))
        .route("/import/create", web::post().to(create))
        .route("/media/{id}/{name}", web::get().to(media_get))
        .route("/media/{id}/{name}", web::put().to(media_put))
        .route("/convert", web::post().to(convert))
        .route("/pdf/{id}", web::get().to(crate::cloud::pdf::export))
        .route("/pdf/{id}", web::post().to(crate::cloud::pdf::export_text))
}

/// 404 `{"error":"notFound"}`.
fn not_found() -> HttpResponse {
    HttpResponse::NotFound().json(serde_json::json!({"error":"notFound"}))
}

/// Store error mapping shared with `create_error`.
fn store_error(e: StoreError) -> HttpResponse {
    match e {
        StoreError::NotFound | StoreError::Forbidden => not_found(),
        e => {
            tracing::warn!(error=%e, "office store failed");
            HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
        }
    }
}

/// A picture pulled out of a packed document for `GET /media/...`.
struct MediaAnswer {
    bytes: Vec<u8>,
    mime: String,
}

/// `GET /media/{id}/{name}`: a picture inside a packed document. 404 when the
/// file, the picture, or packed-ness is missing; media is never executed.
async fn media_get(
    who: Who,
    path: web::Path<(String, String)>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    let (id, name) = path.into_inner();
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let result = web::block(move || -> Result<Option<MediaAnswer>, StoreError> {
        let info = sessions.store.stat(&login, &id)?;
        if !crate::office::archive::is_packed(&info.name) {
            return Ok(None);
        }
        let bytes = sessions.store.read(&login, &id)?;
        // A packed file that does not unpack has no picture to answer.
        let Ok((package, manifest)) = crate::office::archive::unpack_full(&bytes) else {
            return Ok(None);
        };
        let Some((_, data)) = package.media.iter().find(|entry| entry.0 == name) else {
            return Ok(None);
        };
        let mime = manifest
            .media
            .iter()
            .find(|m| m.name == name)
            .map(|m| m.mime.clone())
            .unwrap_or_else(|| "application/octet-stream".to_string());
        Ok(Some(MediaAnswer {
            bytes: data.clone(),
            mime,
        }))
    })
    .await;
    match result {
        Ok(Ok(Some(answer))) => HttpResponse::Ok()
            .content_type(answer.mime)
            .insert_header(("X-Content-Type-Options", "nosniff"))
            .insert_header(("Content-Security-Policy", "sandbox"))
            .insert_header(("Cache-Control", "private, max-age=0, must-revalidate"))
            .body(answer.bytes),
        Ok(Ok(None)) => not_found(),
        Ok(Err(e)) => store_error(e),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// `PUT /media/{id}/{name}`: replace or add a picture inside a packed
/// document; body at most `MAX_MEDIA`, name a valid media name. Answers
/// `{ "name": name }`.
async fn media_put(
    req: HttpRequest,
    who: Who,
    path: web::Path<(String, String)>,
    body: web::Payload,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    let (id, name) = path.into_inner();
    if !crate::office::archive::valid_media_name(&name) {
        return HttpResponse::BadRequest().json(serde_json::json!({"error":"invalidName"}));
    }
    let body =
        match crate::cloud::dav::read_body(body, crate::office::archive::MAX_MEDIA as usize + 1)
            .await
        {
            Ok(bytes) => bytes,
            Err(response) => return response,
        };
    if body.len() as u64 > crate::office::archive::MAX_MEDIA {
        return HttpResponse::PayloadTooLarge().json(serde_json::json!({"error":"tooLarge"}));
    }
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let json_name = name.clone();
    let result = web::block(move || -> Result<(), MediaPutError> {
        let info = sessions
            .store
            .stat(&login, &id)
            .map_err(MediaPutError::Store)?;
        if !crate::office::archive::is_packed(&info.name) {
            return Err(MediaPutError::NotPacked);
        }
        let current = sessions
            .store
            .read(&login, &id)
            .map_err(MediaPutError::Store)?;
        let mut package =
            crate::office::archive::unpack(&current).map_err(MediaPutError::Archive)?;
        match package.media.iter().position(|entry| entry.0 == name) {
            Some(index) => package.media[index].1 = body,
            None => package.media.push((name.clone(), body)),
        }
        let packed = crate::office::archive::pack(&package).map_err(MediaPutError::Archive)?;
        sessions
            .store
            .write(&login, &id, &packed)
            .map_err(MediaPutError::Store)?;
        Ok(())
    })
    .await;
    match result {
        Ok(Ok(())) => HttpResponse::Ok().json(serde_json::json!({ "name": json_name })),
        Ok(Err(MediaPutError::Store(e))) => store_error(e),
        Ok(Err(MediaPutError::NotPacked)) => not_found(),
        Ok(Err(MediaPutError::Archive(e))) => {
            tracing::warn!(error=%e, "office media pack failed");
            HttpResponse::BadRequest().json(serde_json::json!({"error":"invalidName"}))
        }
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// Why `PUT /media/...` failed.
enum MediaPutError {
    Store(StoreError),
    NotPacked,
    Archive(crate::office::archive::ArchiveError),
}

/// `POST /convert` body `{fileId}`: convert a plain `.paper`/`.slides`/
/// `.tmplt` into a packed sibling; the original is untouched.
async fn convert(
    req: HttpRequest,
    who: Who,
    body: web::Json<OpenBody>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    if crate::cloud::server::cross_site(&req) {
        return crate::cloud::api::error(
            StatusCode::FORBIDDEN,
            "crossSite",
            "a request from another site",
        );
    }
    let sessions = sessions.into_inner();
    let login = who.login.clone();
    let file_id = body.into_inner().file_id;
    let result = web::block(move || convert_plain(sessions.store.as_ref(), &login, &file_id)).await;
    match result {
        Ok(Ok((id, info))) => {
            let kind = crate::office::archive::Kind::from_ext(
                crate::office::extension(&info.name)
                    .as_deref()
                    .unwrap_or_default(),
            )
            .map(|k| k.as_str())
            .unwrap_or("paper");
            HttpResponse::Ok()
                .json(serde_json::json!({ "id": id, "name": info.name, "kind": kind }))
        }
        Ok(Err(e)) => convert_error(e),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}

/// Why `POST /convert` failed.
#[derive(Debug, thiserror::Error)]
pub enum ConvertError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("not a plain LosOS Office document")]
    Unsupported,
    #[error("document is not valid UTF-8")]
    NotUtf8,
    #[error(transparent)]
    Archive(#[from] crate::office::archive::ArchiveError),
}

/// Convert plain `.paper`/`.slides`/`.tmplt` `file_id` into a packed sibling
/// with `CreateMode::Unique`, pulling in every referenced sibling picture;
/// the original is unchanged. Returns the new id and [`FileInfo`].
pub fn convert_plain(
    store: &dyn OfficeStore,
    user: &str,
    file_id: &str,
) -> Result<(String, FileInfo), ConvertError> {
    let info = store.stat(user, file_id)?;
    let ext = crate::office::extension(&info.name).unwrap_or_default();
    let kind =
        crate::office::archive::Kind::from_plain_ext(&ext).ok_or(ConvertError::Unsupported)?;
    let bytes = store.read(user, file_id)?;
    let document = String::from_utf8(bytes).map_err(|_| ConvertError::NotUtf8)?;
    let stem = info
        .name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(&info.name)
        .to_string();
    let created_name = format!("{stem}.{}", kind.packed_ext());
    let store_ref = store;
    let file_id_owned = file_id.to_string();
    let user_owned = user.to_string();
    let mut read_picture = |relative: &str| {
        store_ref
            .read_beside(&user_owned, &file_id_owned, relative)
            .ok()
    };
    let packed = crate::office::archive::pack_plain(kind, &stem, &document, &mut read_picture)?;
    let (id, created) = store.create(user, file_id, &created_name, &packed, CreateMode::Unique)?;
    Ok((id, created))
}

/// `ConvertError` to an HTTP response, reusing `create_error` for store
/// failures.
fn convert_error(e: ConvertError) -> HttpResponse {
    match e {
        ConvertError::Store(e) => create_error(CreateError::Store(e)),
        ConvertError::Unsupported => {
            HttpResponse::BadRequest().json(serde_json::json!({"error":"unsupported"}))
        }
        ConvertError::NotUtf8 => {
            HttpResponse::BadRequest().json(serde_json::json!({"error":"notUtf8"}))
        }
        ConvertError::Archive(e) => {
            tracing::warn!(error=%e, "office convert pack failed");
            HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::Config;

    fn files() -> (tempfile::TempDir, CloudFiles, Entry) {
        let dir = tempfile::tempdir().unwrap();
        let cloud = Arc::new(Cloud::open(dir.path(), Config::default()).unwrap());
        cloud.store.ensure_home("matus").unwrap();
        cloud.store.mkdir("matus", "Trips").unwrap();
        let e = cloud
            .store
            .write_bytes("matus", "Trips/Plan.docx", b"one")
            .unwrap()
            .entry;
        (dir, CloudFiles { cloud }, e)
    }

    #[test]
    fn a_file_is_its_owners_by_id_and_nobody_elses() {
        let (_dir, files, e) = files();
        let id = e.id.to_string();
        let info = files.stat("matus", &id).unwrap();
        assert_eq!(info.name, "Plan.docx");
        assert_eq!(files.stat("eva", &id), Err(StoreError::NotFound));
    }

    fn xz_available() -> bool {
        std::process::Command::new("xz")
            .arg("--version")
            .output()
            .is_ok()
    }

    #[test]
    fn convert_plain_pulls_in_sibling_image_and_leaves_original_untouched() {
        if !xz_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let cloud = Arc::new(Cloud::open(dir.path(), Config::default()).unwrap());
        cloud.store.ensure_home("matus").unwrap();
        cloud.store.mkdir("matus", "Trips").unwrap();
        let original = "# Trip\n\n<img src=\"tent.png\"/>\n";
        let e = cloud
            .store
            .write_bytes("matus", "Trips/X.paper", original.as_bytes())
            .unwrap()
            .entry;
        cloud
            .store
            .write_bytes("matus", "Trips/tent.png", b"PNGDATA")
            .unwrap();
        let files = CloudFiles { cloud };
        let id = e.id.to_string();
        let (new_id, info) = convert_plain(&files, "matus", &id).unwrap();
        assert_eq!(info.name, "X.paperx");
        // A sibling image is pulled in.
        let created = files.read("matus", &new_id).unwrap();
        let package = crate::office::archive::unpack(&created).unwrap();
        assert!(
            package
                .media
                .iter()
                .any(|(n, d)| n == "tent.png" && d.as_slice() == b"PNGDATA"),
            "{package:?}"
        );
        // The document is unchanged.
        assert_eq!(package.document, original);
        // The original is untouched.
        assert_eq!(files.read("matus", &id).unwrap(), original.as_bytes());
    }

    #[test]
    fn convert_plain_refuses_non_plain() {
        let (_dir, files, e) = files();
        // `Plan.docx` is not a plain `.paper`/`.slides`/`.tmplt`.
        let id = e.id.to_string();
        assert!(matches!(
            convert_plain(&files, "matus", &id),
            Err(ConvertError::Unsupported)
        ));
    }
}
