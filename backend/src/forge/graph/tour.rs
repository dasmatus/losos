//! A box for the tests that ask it for everything it can answer.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::document::Documents;
use super::test_app::TestBox;
use crate::forge::gitcmd::{FileChange, Signature};

/// The box, and the fields that were asked of it.
#[derive(losos_fields::Fields)]
#[fields(get, edit(asked))]
pub(super) struct Tour {
    on: TestBox,
    documents: Documents,
    asked: BTreeSet<String>,
}

impl Tour {
    pub(super) async fn at(dir: &std::path::Path) -> Tour {
        let on = TestBox::at(dir, true);
        let documents = Documents::of(&on).await;
        Tour {
            on,
            documents,
            asked: BTreeSet::new(),
        }
    }

    /// Everything `field` answers `who`, whole and without an error.
    pub(super) async fn by(&mut self, who: &str, field: &str, variables: Value) -> Value {
        self.asked.insert(field.to_string());
        let query = self.documents.whole(field);
        let mut body = self.on.ask_as(who, &query, variables).await;
        assert_eq!(body.get("errors"), None, "{field}: {body}");
        body["data"][field].take()
    }

    pub(super) async fn eva(&mut self, field: &str, variables: Value) -> Value {
        self.by("eva", field, variables).await
    }

    /// `field` of eva's repository `notes`, with `more` beside its name.
    pub(super) async fn notes(&mut self, field: &str, more: Value) -> Value {
        let mut variables = json!({ "owner": "eva", "repo": "notes" });
        for (name, value) in more.as_object().unwrap() {
            variables[name] = value.clone();
        }
        self.eva(field, variables).await
    }

    /// The branch `fix`, one commit ahead of `main`.
    pub(super) fn branch(&self) -> String {
        let state = self.on.state();
        let dir = state.config().repo_path("eva", "notes");
        state.git().run(&dir, &["branch", "fix", "main"]).unwrap();
        let from = state.git().commit_of(&dir, "fix").unwrap();
        let change = FileChange::build()
            .path("docs/plan b.md")
            .bytes(Some(b"one\ntwo\n"))
            .message("Write a plan")
            .done();
        let who = Signature::new("Eva".into(), "eva@box.local".into());
        let git = state.git();
        git.write_file(&dir, "fix", from.as_deref(), &change, &who)
            .unwrap();
        git.commit_of(&dir, "fix").unwrap().unwrap()
    }
}
