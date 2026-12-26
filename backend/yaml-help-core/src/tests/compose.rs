use super::Written;
use crate::Kind;

fn at(text: &str) -> Written {
    Written::new(Kind::Compose, text)
}

#[test]
fn a_service_offers_what_the_box_uses() {
    let service = at("services:\n  web:\n    |");
    assert!(service.has("image") && service.has("healthcheck"));
    assert!(!service.has("deploy") && !service.has("privileged"));
    let writes = service.writes("healthcheck");
    assert_eq!(writes.as_deref(), Some("healthcheck:\n  ${1}"));
    let writes = service.writes("ports");
    assert_eq!(writes.as_deref(), Some("ports:\n  - ${1}"));
    let restart = at("services:\n  web:\n    restart: |").names();
    assert_eq!(restart, ["unless-stopped", "always", "on-failure", "no"]);
}

#[test]
fn a_service_offers_the_names_of_the_file() {
    let file =
        "services:\n  web:\n    volumes:\n      - |\n  db:\n    image: x\nvolumes:\n  data: {}\n";
    let names = at(file).names();
    assert_eq!(names, ["data", "type", "source", "target", "read_only"]);
    let waits = at("services:\n  web:\n    depends_on: [|]\n  db:\n    image: x\n");
    assert!(waits.has("db"));
}

#[test]
fn what_the_box_leaves_out_or_refuses_says_so() {
    let about = |key: &str| {
        let text = alloc::format!("services:\n  web:\n    |{key}: x\n");
        at(&text).hover().and_then(|(_, about)| about)
    };
    assert_eq!(about("deploy").as_deref(), Some("yamlHelp.unused"));
    assert_eq!(
        about("image").as_deref(),
        Some("yamlHelp.compose.Service.image")
    );
    assert_eq!(about("privileged"), None);
}

#[test]
fn the_services_are_the_outline() {
    use losos_editor_core::Language;
    let file = at("services:\n  web:\n    image: x\n  db:\n    image: y\nvolumes:\n  data:\n");
    let parts = file.file.parts();
    let names: alloc::vec::Vec<_> = parts.iter().map(|part| part.says().as_str()).collect();
    assert_eq!(names, ["web", "db"]);
}
