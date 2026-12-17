//! `GET /cloud/api/office/template/{id}`: the text of a LosOS Office
//! template (`.tmplt`, or `.tmpltx` unpacked), for a document whose front
//! matter names it with `template:`. The editor reads only the template's
//! front matter from it. Any other file answers 404, so the route cannot
//! read arbitrary files out of a packed document or anywhere else.

use crate::cloud::auth::Who;
use crate::office::actix::Sessions;
use crate::office::archive;
use crate::office::store::StoreError;
use actix_web::{web, HttpResponse, Scope};

/// The route's handler and the checks it makes.
pub struct TemplateText;

/// What the store gave back for a template id.
enum Found {
    Text(String),
    NotTemplate,
}

impl TemplateText {
    /// `scope` (the office scope, `office::scope`) with this route in it.
    pub fn route(scope: Scope) -> Scope {
        scope.route("/template/{id}", web::get().to(Self::get))
    }

    /// Whether `name` is a template, plain or packed.
    fn is_template(name: &str) -> bool {
        std::path::Path::new(name).extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("tmplt") || ext.eq_ignore_ascii_case("tmpltx")
        })
    }

    /// The template's text, or `NotTemplate` for any other file or a
    /// packed file that does not unpack.
    fn text(sessions: &Sessions, login: &str, id: &str) -> Result<Found, StoreError> {
        let info = sessions.store.stat(login, id)?;
        if !Self::is_template(&info.name) {
            return Ok(Found::NotTemplate);
        }
        let bytes = sessions.store.read(login, id)?;
        let text = if archive::is_packed(&info.name) {
            match archive::unpack(&bytes) {
                Ok(package) => package.document,
                Err(_) => return Ok(Found::NotTemplate),
            }
        } else {
            match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => return Ok(Found::NotTemplate),
            }
        };
        Ok(Found::Text(text))
    }

    /// `GET /template/{id}`.
    pub async fn get(
        who: Who,
        id: web::Path<String>,
        sessions: web::Data<Sessions>,
    ) -> HttpResponse {
        let id = id.into_inner();
        let sessions = sessions.into_inner();
        let login = who.login.clone();
        let result = web::block(move || Self::text(&sessions, &login, &id)).await;
        match result {
            Ok(Ok(Found::Text(text))) => HttpResponse::Ok()
                .content_type("text/plain; charset=utf-8")
                .insert_header(("X-Content-Type-Options", "nosniff"))
                .insert_header(("Cache-Control", "private, max-age=0, must-revalidate"))
                .body(text),
            Ok(Ok(Found::NotTemplate) | Err(StoreError::NotFound | StoreError::Forbidden)) => {
                HttpResponse::NotFound().json(serde_json::json!({"error":"notFound"}))
            }
            Ok(Err(e)) => {
                tracing::warn!(error=%e, "office template read failed");
                HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
            }
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Found, TemplateText};
    use crate::office::actix::Sessions;
    use crate::office::archive::{self, Kind, Package};
    use crate::office::store::DirStore;
    use std::sync::Arc;

    impl TemplateText {
        /// What the route gives back for `name` in a folder holding `bytes`.
        fn served(name: &str, bytes: &[u8]) -> Option<String> {
            let dir = tempfile::tempdir().expect("tempdir");
            std::fs::write(dir.path().join(name), bytes).expect("write");
            let sessions = Sessions::new(Arc::new(DirStore::new(dir.path())));
            match Self::text(&sessions, "owner", &DirStore::id_for(name)) {
                Ok(Found::Text(text)) => Some(text),
                Ok(Found::NotTemplate) | Err(_) => None,
            }
        }
    }

    #[test]
    fn a_plain_template_is_served_as_text() {
        let text = "---\ntemplate: stn-01-6910\n---\n\n# Title\n";
        assert_eq!(
            TemplateText::served("Letter.tmplt", text.as_bytes()).as_deref(),
            Some(text)
        );
    }

    #[test]
    fn a_packed_template_is_served_unpacked() {
        let package = Package {
            kind: Kind::Template,
            name: "Thesis".into(),
            document: "---\npage:\n  font: Georgia\n---\n".into(),
            media: Vec::new(),
        };
        let bytes = archive::pack(&package).expect("pack");
        assert_eq!(
            TemplateText::served("Thesis.tmpltx", &bytes),
            Some(package.document)
        );
    }

    #[test]
    fn other_files_and_broken_templates_are_not() {
        assert_eq!(TemplateText::served("Notes.paper", b"# Notes\n"), None);
        assert_eq!(
            TemplateText::served("Broken.tmpltx", b"not an archive"),
            None
        );
        assert_eq!(
            TemplateText::served("Bytes.tmplt", &[0xff, 0xfe, 0x00]),
            None
        );
    }

    #[test]
    fn only_templates_are_served() {
        assert!(TemplateText::is_template("Letter.tmplt"));
        assert!(TemplateText::is_template("Thesis.TMPLTX"));
        assert!(!TemplateText::is_template("Notes.paper"));
        assert!(!TemplateText::is_template("Deck.slidesx"));
        assert!(!TemplateText::is_template("secret.tmplt.txt"));
    }
}
