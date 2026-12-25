//! The box's own TLS on its public names.

use crate::{PublicTls, TlsSeen};
use std::string::ToString;

#[test]
fn no_ready_file_means_the_edge_still_ends_tls() {
    let t = PublicTls::from_files(None, None);
    assert_eq!(*t.own(), None);
    assert_eq!(*t.checked_at(), None);
    assert!(t.seen().is_empty());
}

#[test]
fn the_box_reports_its_own_names_and_what_it_saw_from_outside() {
    let t = PublicTls::from_files(
        Some("mattbox.losos.cfd\nNot A Name\nfiles.example.org\n"),
        Some(
            r#"{"checkedAt":"2026-10-28T21:00:00Z","names":{
                "mattbox.losos.cfd":"ok","files.example.org":"foreign",
                "../etc":"ok","x.example":"sideways"}}"#,
        ),
    );
    assert_eq!(
        t.own().as_deref(),
        Some(
            &[
                "mattbox.losos.cfd".to_string(),
                "files.example.org".to_string()
            ][..]
        )
    );
    assert_eq!(t.checked_at().as_deref(), Some("2026-10-28T21:00:00Z"));
    assert_eq!(t.seen().len(), 2);
    assert_eq!(t.seen()["mattbox.losos.cfd"], TlsSeen::Ok);
    assert_eq!(t.seen()["files.example.org"], TlsSeen::Foreign);
    // An empty file is still the box ending TLS: it lapsed, and the
    // edge does not take it back.
    assert_eq!(
        *PublicTls::from_files(Some(""), Some("not json")).own(),
        Some(vec![])
    );
}
