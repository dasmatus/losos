//! The files people send with an issue. A file belongs to the project, so
//! an issue still being written can have one: its words link to it.

use super::{caller, find_project};
use crate::cloud::convert::Signed;
use crate::forge::api::Answer;
use crate::forge::db::{Permission, Store};
use crate::forge::server::{Fail, State};
use actix_files::NamedFile;
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use losos_forge_core::issues::Attached;
use losos_forge_core::records::ProjectFile;
use losos_forge_core::tracker::{Rights, SentFile};
use serde::Deserialize;
use std::io::Write;

/// What the address of a new file says of it.
#[derive(Deserialize)]
struct Said {
    name: String,
}

/// The two routes: send one, and fetch one. Both keep an address of their
/// own (`forge::graph::kept`), since they carry bytes.
pub(crate) struct Files;

impl Files {
    pub(crate) fn routes(scope: actix_web::Scope) -> actix_web::Scope {
        scope
            .route("/tracker/projects/{key}/files", web::post().to(Self::send))
            .route(
                "/tracker/files/{uuid}/{name}",
                web::get()
                    .to(|req, path, state| std::future::ready(Self::fetch(&req, &path, &state))),
            )
    }

    /// Whoever may comment in the project may send a file with the comment.
    async fn send(
        req: HttpRequest,
        key: web::Path<String>,
        said: web::Query<Said>,
        body: web::Payload,
        state: web::Data<State>,
    ) -> Answer {
        let c = caller(&req, &state, true)?;
        let (project, _) = find_project(&state, &c, &key, Permission::Read)?;
        let name = SentFile::name(&said.name)?;
        let folder = state.config().issue_files();
        std::fs::create_dir_all(&folder)?;
        let (temporary, size) = Self::receive(&folder, body).await?;
        let uuid = Store::new_file_id()?;
        let path = folder.join(&uuid);
        temporary
            .persist(&path)
            .map_err(|failed| Fail::from(failed.error))?;
        let file = ProjectFile::build()
            .uuid(uuid)
            .project_id(project.id())
            .name(name)
            .size(size.signed())
            .done();
        let sender = c.user().map(crate::forge::db::User::id);
        if let Err(error) = state.store().add_project_file(&file, sender) {
            let _ = std::fs::remove_file(&path);
            return Err(error.into());
        }
        Ok(HttpResponse::Created().json(file))
    }

    /// The body, written down as it arrives.
    async fn receive(
        folder: &std::path::Path,
        mut body: web::Payload,
    ) -> Result<(tempfile::NamedTempFile, usize), Fail> {
        let mut file = tempfile::NamedTempFile::new_in(folder)?;
        let mut size = 0;
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(|_| Fail::bad("The upload was cut short."))?;
            size += chunk.len();
            if size > SentFile::most_bytes() {
                return Err(Fail::new(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "The file is larger than 100 MiB.",
                ));
            }
            file.write_all(&chunk)?;
        }
        if size == 0 {
            return Err(Fail::bad("The file is empty."));
        }
        Ok((file, size))
    }

    /// The same answer for a file one may not see as for one that is not
    /// there. The name in the address is for whoever saves it.
    fn fetch(
        req: &HttpRequest,
        path: &web::Path<(String, String)>,
        state: &web::Data<State>,
    ) -> Answer {
        let c = caller(req, state, false)?;
        let missing = || Fail::not_found("file");
        if !Attached::is_id(&path.0) {
            return Err(missing());
        }
        let file = state.store().project_file(&path.0)?.ok_or_else(missing)?;
        let project = state
            .store()
            .project_by_id(file.project_id())?
            .ok_or_else(missing)?;
        let held = state.store().project_permission(&c, &project)?;
        Rights::sees(held, Permission::Read, "file")?;
        let bytes = NamedFile::open(state.config().issue_files().join(file.uuid()))
            .map_err(|_| missing())?;
        Ok(Self::answer(req, bytes, file.name()))
    }

    fn answer(req: &HttpRequest, bytes: NamedFile, name: &str) -> HttpResponse {
        let shown = SentFile::shown_as(name).and_then(|kind| kind.parse().ok());
        let saved = shown.is_none();
        let mut answer = bytes
            .disable_content_disposition()
            .set_content_type(shown.unwrap_or(mime::APPLICATION_OCTET_STREAM))
            .into_response(req);
        let headers = answer.headers_mut();
        for (name, value) in [
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::CACHE_CONTROL, "private, no-cache"),
            (
                header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; sandbox",
            ),
        ] {
            headers.insert(name, header::HeaderValue::from_static(value));
        }
        if saved {
            if let Ok(value) = Attached::disposition(name).parse() {
                headers.insert(header::CONTENT_DISPOSITION, value);
            }
        }
        answer
    }
}
