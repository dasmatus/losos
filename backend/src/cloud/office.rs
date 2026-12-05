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
}
