use alloc::string::ToString;

use losos_editor_core::Language;

use crate::{Kind, YamlFile};

#[test]
fn a_file_is_known_by_its_name() {
    for (name, kind) in [
        (
            "file:///home/me/board/.github/workflows/ci.yml",
            Kind::Workflow,
        ),
        ("compose.yaml", Kind::Compose),
        ("/srv/docker-compose.prod.yml", Kind::Compose),
        ("user-data", Kind::CloudInit),
        ("cloud-init.yaml", Kind::CloudInit),
        ("composer.yml", Kind::Plain),
        ("notes.yaml", Kind::Plain),
    ] {
        assert_eq!(Kind::of(name, "a: 1\n"), kind, "{name}");
    }
}

#[test]
fn or_by_what_stands_in_it() {
    for (text, kind) in [
        ("name: CI\non: push\njobs:\n  a:\n", Kind::Workflow),
        ("services:\n  web:\n", Kind::Compose),
        ("#cloud-config\nusers: []\n", Kind::CloudInit),
        ("jobs: 3\n", Kind::Plain),
    ] {
        assert_eq!(Kind::of("ci.yml", text), kind, "{text}");
    }
}

#[test]
fn other_yaml_is_only_held_to_being_yaml() {
    let file = |text: &str| YamlFile::new(Kind::Plain, text.to_string());
    assert_eq!(file("a: 1\nwhatever: [x]\n---\nb: 2\n").flaws().len(), 0);
    assert_eq!(file("a: 1\n").offers(0), None);
    let broken = file("a: [1, 2\nb: 3\n").flaws();
    assert_eq!(broken.len(), 1);
    assert!(!broken[0].translated());
    let says = broken[0].says();
    assert!(
        says.starts_with("did not find expected ',' or ']',"),
        "{says}"
    );
}

#[test]
fn a_word_still_being_typed_is_marked_without_its_indentation() {
    let text = "jobs:\n  a:\n    needs: b\n    st";
    let flaws = YamlFile::new(Kind::Plain, text.to_string()).flaws();
    assert_eq!(&text[flaws[0].range().clone()], "st");
}
