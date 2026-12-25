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
    let package = Package::build()
        .kind(Kind::Template)
        .name("Thesis".into())
        .document("---\npage:\n  font: Georgia\n---\n".into())
        .media(Vec::new())
        .done();
    let bytes = archive::pack(&package).expect("pack");
    assert_eq!(
        TemplateText::served("Thesis.tmpltx", &bytes),
        Some(package.into_document())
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
