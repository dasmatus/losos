//! LosOS Office over the cloud's own files: which types it opens, and how
//! a document opens or is offered for import.

use super::*;
use losos_ctl::cloud::office::CloudFiles;
use losos_ctl::office::actix::Sessions;
use serde_json::{json, Value};

/// A cloud whose Office works on Alice's three files.
struct Desk {
    cloud: Arc<Cloud>,
    _folder: tempfile::TempDir,
}

impl Desk {
    fn new() -> Desk {
        let (folder, cloud) = cloud();
        let files = Arc::new(CloudFiles::new(cloud.clone()));
        let _ = cloud.office().set(Arc::new(Sessions::new(files)));
        cloud.store().ensure_home("alice").unwrap();
        for name in ["Plan.docx", "Note.paper", "archive.xyz"] {
            cloud.store().write_bytes("alice", name, b"one").unwrap();
        }
        Desk {
            cloud,
            _folder: folder,
        }
    }

    fn id(&self, name: &str) -> String {
        self.cloud
            .store()
            .stat("alice", name)
            .unwrap()
            .id()
            .to_string()
    }

    fn post(query: &str, variables: &Value) -> TestRequest {
        TestRequest::post()
            .uri("/cloud/api/graphql")
            .insert_header(("host", "box.local"))
            .insert_header(("origin", "https://box.local"))
            .set_json(json!({ "query": query, "variables": variables }))
    }

    fn open(&self, name: &str) -> TestRequest {
        let query = "mutation ($id: String!) { it: officeOpen(input: { fileId: $id }) {
            kind fileId name writable extension importTarget } }";
        Desk::post(query, &json!({ "id": self.id(name) }))
    }

    async fn send(&self, request: TestRequest) -> (u16, Value) {
        let app = app!(self.cloud);
        let answer = call_service(&app, request.to_request()).await;
        let status = answer.status().as_u16();
        (status, serde_json::from_str(&text(answer).await).unwrap())
    }
}

#[actix_web::test]
async fn a_signed_in_person_sees_the_types_office_opens() {
    let query = "{ officeTypes { extensions { extension mode edit importTarget } } }";
    let request = as_alice(Desk::post(query, &Value::Null));
    let (status, answer) = Desk::new().send(request).await;
    assert_eq!(status, 200);
    let types = answer["data"]["officeTypes"]["extensions"].as_array();
    let types = types.unwrap_or_else(|| panic!("{answer}"));
    for kind in [
        json!({ "extension": "docx", "mode": "import", "edit": false, "importTarget": "paper" }),
        json!({ "extension": "paper", "mode": "native", "edit": true, "importTarget": null }),
    ] {
        assert!(types.contains(&kind), "{kind} in {answer}");
    }
}

#[actix_web::test]
async fn a_native_document_opens_and_a_legacy_one_is_offered_for_import() {
    let desk = Desk::new();
    let (_, answer) = desk.send(as_alice(desk.open("Plan.docx"))).await;
    let wanted = json!({ "kind": "import", "fileId": desk.id("Plan.docx"), "name": "Plan.docx",
        "writable": null, "extension": "docx", "importTarget": "paper" });
    assert_eq!(answer["data"]["it"], wanted, "{answer}");

    let (_, answer) = desk.send(as_alice(desk.open("Note.paper"))).await;
    let wanted = json!({ "kind": "native", "fileId": desk.id("Note.paper"), "name": "Note.paper",
        "writable": true, "extension": "paper", "importTarget": null });
    assert_eq!(answer["data"]["it"], wanted, "{answer}");
}

#[actix_web::test]
async fn a_stranger_another_site_and_an_unknown_type_are_refused() {
    let desk = Desk::new();
    let (status, _) = desk.send(desk.open("Plan.docx")).await;
    assert_eq!(status, 401);

    let elsewhere = desk
        .open("Plan.docx")
        .insert_header(("origin", "https://evil.example"));
    assert_eq!(desk.send(as_alice(elsewhere)).await.0, 403);

    let bob = desk
        .open("Plan.docx")
        .insert_header(("x-losos-cloud-user", "bob"));
    let (_, answer) = desk.send(bob).await;
    let wanted = json!({ "status": 404, "code": "notFound" });
    assert_eq!(answer["errors"][0]["extensions"], wanted, "{answer}");

    let (_, answer) = desk.send(as_alice(desk.open("archive.xyz"))).await;
    let wanted = json!({ "status": 422, "code": "unsupported", "extension": "xyz" });
    assert_eq!(answer["errors"][0]["extensions"], wanted, "{answer}");
}
