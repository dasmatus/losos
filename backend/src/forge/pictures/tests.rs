use std::path::Path;

use actix_web::http::StatusCode;

use super::Pictures;
use crate::forge::gitcmd::{FileChange, Signature};
use crate::forge::server::State;
use crate::forge::test_box::state_at;

/// A repository with one commit that holds `files`.
struct Kept(State, String);

impl Kept {
    fn at(dir: &Path, files: &[(&str, &[u8])]) -> Kept {
        let state = state_at(dir);
        let repo = dir.join("r.git");
        state.git().init_bare(&repo, "main").unwrap();
        let who = Signature::new("Eva".into(), "eva@box.local".into());
        let mut commit: Option<String> = None;
        for (path, bytes) in files {
            let change = FileChange::build()
                .path(path)
                .bytes(Some(bytes))
                .message("Add")
                .done();
            let made = state
                .git()
                .write_file(&repo, "main", commit.as_deref(), &change, &who);
            commit = Some(made.unwrap());
        }
        Kept(state, commit.unwrap())
    }

    fn status(&self, dir: &Path, file: &str) -> StatusCode {
        let read = Pictures::read(&self.0, &dir.join("r.git"), &self.1, file);
        match Pictures::answer(read.unwrap()) {
            Ok(answer) => answer.status(),
            Err(fail) => actix_web::ResponseError::status_code(&fail),
        }
    }
}

#[test]
fn a_picture_is_served_closed() {
    let tmp = tempfile::tempdir().unwrap();
    let kept = Kept::at(tmp.path(), &[("img/a b.PNG", b"\x89PNG")]);
    let repo = tmp.path().join("r.git");
    let read = Pictures::read(&kept.0, &repo, &kept.1, "img/a b.PNG");
    let answer = Pictures::answer(read.unwrap()).unwrap();
    let header = |name: &str| answer.headers().get(name).unwrap().to_str().unwrap();
    assert_eq!(header("content-type"), "image/png");
    assert_eq!(header("x-content-type-options"), "nosniff");
    assert_eq!(
        header("content-security-policy"),
        "default-src 'none'; sandbox"
    );
}

#[test]
fn only_raster_pictures_that_are_there() {
    let tmp = tempfile::tempdir().unwrap();
    let files: [(&str, &[u8]); 3] = [("a.png", b"x"), ("a.svg", b"<svg/>"), ("page.html", b"<p>")];
    let kept = Kept::at(tmp.path(), &files);
    assert_eq!(kept.status(tmp.path(), "a.png"), StatusCode::OK);
    for file in ["a.svg", "page.html", "b.png", "../a.png", ""] {
        assert_eq!(
            kept.status(tmp.path(), file),
            StatusCode::NOT_FOUND,
            "{file}"
        );
    }
}
