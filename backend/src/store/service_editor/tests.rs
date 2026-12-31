//! Changing a Store service's Compose file against the fake.

use super::*;
use crate::fake::FakeLosos;
use crate::store::Forbidden;

fn text(image: &str, port: u16) -> AppSource {
    let compose = format!(
        "services:\n  service:\n    image: {image}\n    user: \"70\"\n    ports: [{port}]\n    \
         volumes: [\"data:/data\"]\nvolumes: {{ data: {{}} }}\n"
    );
    AppSource::new(compose, Vec::new())
}

fn world() -> FakeLosos {
    let mut losos = FakeLosos::default();
    let record: StoreInstalled = serde_json::from_value(json!({
        "id": "ins-1", "itemId": "service:web", "kind": "service", "name": "Web",
        "source": "losos", "publisher": "x", "installRef": "x", "target": "box",
        "installedAt": "", "values": { "port": 8080, "frontPort": 30000 },
    }))
    .unwrap();
    losos.store_mut().installed_mut().push(record);
    let of = SourceOf::Service("ins-1");
    losos
        .sources_mut()
        .put(of, Edition::Stores, text("web:1", 8080));
    losos
}

#[test]
fn an_administrator_runs_a_service_from_their_own_file_and_goes_back() {
    let mut losos = world();
    let editor = ServiceEditor::new("ins-1");
    let opened = editor.open(&mut losos, true).unwrap();
    assert_eq!(
        (&opened["own"], &opened["worked"]),
        (&json!(false), &json!(null))
    );
    let revision = opened["revision"].as_str().unwrap().to_string();
    let saved = editor
        .save(&mut losos, &text("web:2", 8081), Some(&revision), true)
        .unwrap();
    assert_eq!(saved["own"], true);
    assert!(saved["compose"].as_str().unwrap().contains("web:2"));
    let record = &losos.store().installed()[0];
    assert_eq!(record.page_port(), Some(8081));
    assert_eq!(
        *record.compose().as_ref().unwrap().revision(),
        saved["revision"]
    );

    let late = editor.save(&mut losos, &text("web:3", 8081), Some(&revision), true);
    assert!(late.unwrap_err().downcast_ref::<Conflict>().is_some());

    editor.reset(&mut losos, true).unwrap();
    assert_eq!(losos.store().installed()[0].page_port(), Some(8080));
    let opened = editor.open(&mut losos, true).unwrap();
    assert_eq!(
        (&opened["own"], &opened["revision"]),
        (&json!(false), &json!(revision))
    );
}

#[test]
fn a_file_that_does_not_start_leaves_the_last_one_that_did() {
    let mut losos = world();
    let editor = ServiceEditor::new("ins-1");
    let mut save = |image: &str, phase: Phase| {
        editor
            .save(&mut losos, &text(image, 8080), None, true)
            .unwrap();
        losos
            .sources_mut()
            .phases_mut()
            .insert("ins-1".into(), phase);
        editor.open(&mut losos, true).unwrap()["worked"].take()
    };
    assert_eq!(save("web:2", Phase::Failed), json!(null));
    assert_eq!(save("web:3", Phase::Running), json!(null));
    let kept = save("web:4", Phase::Failed);
    assert!(kept["compose"].as_str().unwrap().contains("web:3"));
}

#[test]
fn only_an_administrator_and_only_what_the_box_runs() {
    let mut losos = world();
    let editor = ServiceEditor::new("ins-1");
    let turned = editor.open(&mut losos, false).unwrap_err();
    assert!(turned.downcast_ref::<Forbidden>().is_some());
    assert!(editor
        .save(&mut losos, &text("web:2", 8080), None, false)
        .is_err());
    assert!(editor.reset(&mut losos, false).is_err());
    let host = "services:\n  web:\n    image: a\n    volumes: [\"/etc:/etc\"]\n";
    let refused = editor
        .save(
            &mut losos,
            &AppSource::new(host.into(), Vec::new()),
            None,
            true,
        )
        .unwrap_err();
    assert!(refused.downcast_ref::<Invalid>().is_some(), "{refused}");
    assert!(losos.store().installed()[0].compose().is_none());
    assert!(ServiceEditor::new("ins-2").open(&mut losos, true).is_err());
}

#[test]
fn the_stores_file_gets_its_secrets_from_the_record() {
    let mut losos = world();
    losos.store_mut().installed_mut()[0].set_values(Some(json!({
        "port": 8080, "frontPort": 30000, "POSTGRES_PASSWORD": "sword$fish",
    })));
    let kept = AppSource::new(
        text("postgres:17", 8080).compose().clone(),
        vec![("POSTGRES_PASSWORD".into(), String::new())],
    );
    let of = SourceOf::Service("ins-1");
    losos.sources_mut().put(of, Edition::Stores, kept);
    let opened = ServiceEditor::new("ins-1").open(&mut losos, true).unwrap();
    assert_eq!(opened["files"]["POSTGRES_PASSWORD"], "sword$fish");
}
