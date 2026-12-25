//! The Office folder host over HTTP, on a temporary folder: its GraphQL
//! fields with everything they can be asked for, and what stays shut.

use actix_web::test::TestRequest;
use serde_json::{json, Value};
use shelf::Shelf;

#[path = "office_graph/shelf.rs"]
mod shelf;

#[actix_web::test]
async fn the_files_are_listed_with_what_can_be_done_with_each() {
    let host = Shelf::new();
    let query = "{ it: officeFiles { files {
        id name folder size modified writable mode importTarget } } }";
    let listed = host.field(query, Value::Null).await;
    let files = listed["files"].as_array().unwrap();
    // The .rtf is not LosOS Office's.
    assert_eq!(files.len(), 5, "{listed}");
    let named = |name: &str| files.iter().find(|file| file["name"] == name).unwrap();

    let note = named("Note.paper");
    assert_eq!(note["id"], Shelf::id("Note.paper"));
    assert_eq!(note["folder"], "");
    assert_eq!(note["size"], 7);
    assert!(note["modified"].as_f64().unwrap() > 1.6e12, "{note}");
    assert_eq!(note["writable"], true);
    assert_eq!(note["mode"], "native");
    assert_eq!(note["importTarget"], Value::Null);

    let deck = named("Deck.pptx");
    assert_eq!(deck["folder"], "Talks");
    assert_eq!(deck["writable"], false);
    assert_eq!(deck["mode"], "import");
    assert_eq!(deck["importTarget"], "slides");
}

#[actix_web::test]
async fn the_types_say_how_each_one_opens() {
    let query = "{ it: officeTypes { extensions { extension mode edit importTarget } } }";
    let types = Shelf::new().field(query, Value::Null).await;
    let types = types["extensions"].as_array().unwrap();
    let wanted = [
        json!({ "extension": "paper", "mode": "native", "edit": true, "importTarget": null }),
        json!({ "extension": "docx", "mode": "import", "edit": false, "importTarget": "paper" }),
        json!({ "extension": "pdf", "mode": "view", "edit": false, "importTarget": null }),
    ];
    for kind in wanted {
        assert!(types.contains(&kind), "{kind} in {types:?}");
    }
}

#[actix_web::test]
async fn a_document_opens_in_the_way_of_its_type() {
    let host = Shelf::new();
    let wanted = [
        ("Note.paper", "native", json!(true), "paper", Value::Null),
        ("Trip.docx", "import", Value::Null, "docx", json!("paper")),
        ("Scan.pdf", "view", Value::Null, "pdf", Value::Null),
    ];
    for (name, kind, writable, extension, target) in wanted {
        let id = Shelf::id(name);
        let opened = host.field(Shelf::open(), json!({ "id": id })).await;
        let document = json!({ "kind": kind, "fileId": id, "name": name,
            "writable": writable, "extension": extension, "importTarget": target });
        assert_eq!(opened, document);
    }
}

#[actix_web::test]
async fn a_word_file_is_read_as_html() {
    let id = Shelf::id("Trip.docx");
    let read = Shelf::new()
        .field(Shelf::prepare(), json!({ "id": id }))
        .await;
    assert_eq!(read["name"], "Trip.docx");
    assert_eq!(read["target"], "paper");
    let html = read["html"].as_str().unwrap();
    assert!(html.contains("<w-t>Trip plan</w-t>"), "{html}");
}

#[actix_web::test]
async fn a_refusal_keeps_its_status_and_code() {
    let host = Shelf::new();
    for query in [Shelf::open(), Shelf::prepare()] {
        let missing = json!({ "id": Shelf::id("Nothing.docx") });
        let (message, details) = host.refusal(query, missing).await;
        assert_eq!(message, "notFound");
        assert_eq!(details, json!({ "status": 404, "code": "notFound" }));

        let letter = json!({ "id": Shelf::id("Letter.rtf") });
        let (_, details) = host.refusal(query, letter).await;
        let wanted = json!({ "status": 422, "code": "unsupported", "extension": "rtf" });
        assert_eq!(details, wanted);
    }
    let broken = json!({ "id": Shelf::id("Broken.docx") });
    let (_, details) = host.refusal(Shelf::prepare(), broken).await;
    assert_eq!(details, json!({ "status": 400, "code": "badFile" }));
}

#[actix_web::test]
async fn nobody_named_is_nobody_answered() {
    let mut host = Shelf::new();
    host.set_person(None);
    let query = "{ officeFiles { files { name } } }";
    for (path, body) in [
        ("/office/api/graphql", json!({ "query": query })),
        ("/office/api/import/create", json!({})),
    ] {
        let (status, refused) = host.post(path, body).await;
        assert_eq!(status, 401, "{path}");
        assert_eq!(refused["code"], "signIn", "{path}");
        assert!(refused["error"].is_string(), "{path}");
    }
}

#[actix_web::test]
async fn the_routes_behind_the_fields_are_shut_from_outside() {
    let host = Shelf::new();
    for path in ["/office/api/files", "/office/api/extensions"] {
        let (status, refused) = host.send(TestRequest::get().uri(path)).await;
        assert_eq!(
            (status, &refused["code"]),
            (404, &json!("notFound")),
            "{path}"
        );
        assert_eq!(refused["error"], "no such call", "{path}");
    }
    let note = json!({ "fileId": Shelf::id("Note.paper") });
    for path in ["/office/api/open", "/office/api/import/prepare"] {
        let (status, refused) = host.post(path, note.clone()).await;
        assert_eq!(status, 404, "{path}");
        assert_eq!(refused["error"], "no such call", "{path}");
    }
}

#[actix_web::test]
async fn an_import_is_still_created_with_its_pictures() {
    let host = Shelf::new();
    let create = |name: &str| {
        json!({ "fileId": Shelf::id(name), "body": "# Trip plan\n",
            "media": { "tent.png": "aGVsbG8=" } })
    };
    let path = "/office/api/import/create";
    let (status, refused) = host.post(path, create("Nothing.docx")).await;
    assert_eq!(status, 404);
    // The route's own answer, not the wall's.
    assert_eq!(refused["error"], "notFound");

    let foreign = TestRequest::post().uri(path).set_json(create("Trip.docx"));
    let foreign = foreign.insert_header(("origin", "http://box.local:8096"));
    let (status, refused) = host.send(foreign).await;
    assert_eq!((status, &refused["code"]), (403, &json!("crossSite")));

    // Packing runs xz, as on the box.
    let xz = std::process::Command::new("xz").arg("--version").output();
    if xz.is_err() {
        eprintln!("skipping the packing: no xz");
        return;
    }
    let (status, made) = host.post(path, create("Trip.docx")).await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(made["name"], "Trip.paperx");
    assert_eq!(made["kind"], "paper");
    let opened = host.field(Shelf::open(), json!({ "id": made["id"] })).await;
    assert_eq!(opened["kind"], "native");
}
