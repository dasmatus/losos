//! The host on a temporary folder, and how the tests ask it.

use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::App;
use losos_ctl::office::host::Host;
use serde_json::{json, Value};
use std::io::{Cursor, Write};

/// A host over a folder with one file of every kind.
#[derive(losos_fields::Fields)]
#[fields(set(person))]
pub(crate) struct Shelf {
    folder: tempfile::TempDir,
    person: Option<&'static str>,
}

impl Shelf {
    pub(crate) fn new() -> Shelf {
        let folder = tempfile::tempdir().unwrap();
        let put = |name: &str, bytes: &[u8]| std::fs::write(folder.path().join(name), bytes);
        put("Note.paper", b"# Note\n").unwrap();
        put("Trip.docx", &Shelf::docx()).unwrap();
        put("Broken.docx", b"no package").unwrap();
        put("Scan.pdf", b"%PDF-1.7").unwrap();
        put("Letter.rtf", b"{\\rtf1}").unwrap();
        std::fs::create_dir(folder.path().join("Talks")).unwrap();
        put("Talks/Deck.pptx", b"no package").unwrap();
        Shelf {
            folder,
            person: Some("eva"),
        }
    }

    /// The host's id of a file: its path under the folder, in hex.
    pub(crate) fn id(name: &str) -> String {
        let hex = name.bytes().map(|byte| [byte >> 4, byte & 15]);
        hex.flatten()
            .filter_map(|digit| char::from_digit(digit.into(), 16))
            .collect()
    }

    fn docx() -> Vec<u8> {
        let mut package = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        package.start_file("word/document.xml", options).unwrap();
        package
            .write_all(b"<w:document><w:t>Trip plan</w:t></w:document>")
            .unwrap();
        package.finish().unwrap().into_inner()
    }

    pub(crate) async fn send(&self, request: TestRequest) -> (u16, Value) {
        let routes = Host::new(self.folder.path()).configure();
        let app = init_service(App::new().configure(routes)).await;
        let request = match self.person {
            Some(login) => request.insert_header(("x-losos-cloud-user", login)),
            None => request,
        };
        let answer = call_service(&app, request.to_request()).await;
        let status = answer.status().as_u16();
        let body = read_body(answer).await;
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    pub(crate) async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let request = TestRequest::post().uri(path).set_json(body);
        self.send(request).await
    }

    pub(crate) async fn ask(&self, query: &str, variables: Value) -> (u16, Value) {
        let asked = json!({ "query": query, "variables": variables });
        self.post("/office/api/graphql", asked).await
    }

    /// The value of a request's one field, which nothing refused.
    pub(crate) async fn field(&self, query: &str, variables: Value) -> Value {
        let (status, mut answer) = self.ask(query, variables).await;
        assert_eq!(status, 200, "{answer}");
        assert!(answer.get("errors").is_none(), "{answer}");
        answer["data"]["it"].take()
    }

    /// The refusal of a request's one field: its message and extensions.
    pub(crate) async fn refusal(&self, query: &str, variables: Value) -> (Value, Value) {
        let (status, mut answer) = self.ask(query, variables).await;
        assert_eq!(status, 200, "{answer}");
        let mut error = answer["errors"][0].take();
        (error["message"].take(), error["extensions"].take())
    }

    pub(crate) fn open() -> &'static str {
        "mutation ($id: String!) { it: officeOpen(input: { fileId: $id }) {
            kind fileId name writable extension importTarget } }"
    }

    pub(crate) fn prepare() -> &'static str {
        "mutation ($id: String!) { it: officeImportPrepare(input: { fileId: $id }) {
            html name target } }"
    }
}
