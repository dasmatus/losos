//! Where a project's file is looked for, and what follows from it.

use alloc::string::{String, ToString};

use losos_states::State;
use serde_json::json;

use super::pretend::Pretend;
use crate::project::Markdown;
use crate::{Hands, Kind, Model};

fn readme(text: &str) -> String {
    json!({ "full_description": text }).to_string()
}

fn compose(mode: &str) -> String {
    json!({ "services": { "wiki": {
        "image": "team/wiki", "environment": { "MODE": mode }, "ports": ["3000:3000"],
    } } })
    .to_string()
}

fn with_file(mode: &str) -> Pretend {
    let mut pretend = Pretend::new("team/wiki:1", &[]);
    pretend.set_pages(
        [
            (
                "https://hub.docker.com/v2/repositories/team/wiki/",
                readme("[![ci](https://github.com/actions/x)] https://github.com/people/wiki."),
            ),
            (
                "https://raw.githubusercontent.com/people/wiki/HEAD/compose.yaml",
                compose(mode),
            ),
        ]
        .into(),
    );
    pretend
}

#[test]
fn a_projects_file_helps_without_a_model_even_at_their_limit() {
    let pretend = with_file("production");
    for model in Model::all() {
        let mut book = pretend.book().borrow_mut();
        book.rests_mut().limited(model, 1000, Some(9000));
    }
    let service = pretend.service(Kind::App, "wiki").unwrap();
    assert!(pretend.book().borrow().is_due(&service, 1000));
    assert_eq!(pretend.run(), (State::Done, "projectFile".to_string()));
    assert_eq!(pretend.asked(), []);
    assert_eq!(
        *pretend.did().borrow(),
        ["fetch", "fetch", "adopt", "forget"]
    );
    let book = pretend.book().borrow();
    let last = book.last(Kind::App, "wiki").unwrap();
    assert_eq!(
        last.view()["sources"],
        json!(["https://github.com/people/wiki/blob/HEAD/compose.yaml"])
    );
}

#[test]
fn when_it_does_not_help_the_models_are_next() {
    let mut pretend = with_file("production");
    pretend.set_works(false);
    assert_eq!(pretend.run(), (State::Failed, "projectNoHelp".to_string()));
    assert_eq!(pretend.did().borrow().last(), Some(&"restore"));
    let service = pretend.service(Kind::App, "wiki").unwrap();
    assert!(!pretend.book().borrow().may_look(&service, 1000));
    assert!(pretend.book().borrow().may_look(&service, 90_000));
    assert!(pretend.book().borrow().is_due(&service, 1000));
    pretend.run();
    assert_eq!(pretend.asked().first(), Some(&Model::DeepSeekFlash));
}

#[test]
fn a_private_image_is_looked_up_nowhere() {
    let mut pretend = with_file("production");
    pretend.set_registry(401);
    assert_eq!(pretend.run().0, State::Refused);
    assert_eq!(*pretend.did().borrow(), ["fetch"]);
}

#[test]
fn a_readme_shows_its_compose_files_and_its_repository() {
    let text =
        "# Wiki\n```sh\ndocker run team/wiki\n```\n1. Save:\n   ```yaml\n   services:\n     \
        wiki:\n       image: team/wiki\n   ```\n";
    assert_eq!(
        Markdown::of(text).compose_files(),
        ["services:\n  wiki:\n    image: team/wiki\n"]
    );
    let links = Markdown::of("https://github.com/a/badge (https://github.com/Team/docs.git)");
    assert_eq!(links.repository("team", "wiki"), Some("Team/docs".into()));
    assert_eq!(links.repository("other", "wiki"), None);
}
