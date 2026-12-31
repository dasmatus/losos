use super::*;
use crate::forge::gitcmd::{FileChange, Signature};
use crate::forge::test_box::state_at;
use std::collections::BTreeSet;
use std::io::Read as _;

/// The names in the archive of a commit with `files`, for one language.
fn packed(files: &[&str], speaks: Speaks) -> Result<BTreeSet<String>, StatusCode> {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_at(tmp.path());
    let repo = tmp.path().join("r.git");
    state.git().init_bare(&repo, "main").unwrap();
    let who = Signature::new("Eva".into(), "eva@box.local".into());
    let mut commit: Option<String> = None;
    for path in files {
        let change = FileChange::build()
            .path(path)
            .bytes(Some(b"text"))
            .message("Add")
            .done();
        let git = state.git();
        let made = git.write_file(&repo, "main", commit.as_deref(), &change, &who);
        commit = Some(made.unwrap());
    }
    let packed = Sources::pack(state.git(), &repo, &commit.unwrap(), speaks)
        .map_err(|fail| actix_web::ResponseError::status_code(&fail))?;
    let mut whole = Vec::new();
    let mut unpacked = flate2::read::GzDecoder::new(packed.as_slice());
    unpacked.read_to_end(&mut whole).unwrap();
    let mut archive = tar::Archive::new(whole.as_slice());
    let entries = archive.entries().unwrap().map(|entry| entry.unwrap());
    let files = entries.filter(|entry| entry.header().entry_type().is_file());
    Ok(files
        .map(|entry| entry.path().unwrap().display().to_string())
        .collect())
}

#[test]
fn a_server_gets_the_files_it_reads_and_no_others() {
    let files = [
        "Cargo.toml",
        "Cargo.lock",
        "deep/down/a b.rs",
        "lib.rs",
        "notes.md",
        "secret.env",
        "page.ts",
    ];
    let rust = ["Cargo.toml", "deep/down/a b.rs", "lib.rs"].map(String::from);
    assert_eq!(packed(&files, Speaks::Rust).unwrap(), rust.into());
    let script = ["page.ts"].map(String::from);
    assert_eq!(packed(&files, Speaks::Script).unwrap(), script.into());
}

#[test]
fn a_repository_without_the_language_has_nothing_to_give() {
    let none = packed(&["lib.rs"], Speaks::Python);
    assert_eq!(none.unwrap_err(), StatusCode::NOT_FOUND);
}
