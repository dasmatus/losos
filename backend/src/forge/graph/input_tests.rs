//! A field of a change that is left out, null or set means what it did in
//! a route's JSON body.

use serde_json::{json, Value};

use super::document::Documents;
use super::test_app::TestBox;

/// A box with one issue, `NOT-1`, estimated, due and given to eva.
struct Issue {
    on: TestBox,
    edit: String,
}

impl Issue {
    async fn at(dir: &std::path::Path) -> Issue {
        let on = TestBox::at(dir, true);
        let documents = Documents::of(&on).await;
        let whole = |field| documents.whole(field);
        let project = json!({ "input": { "name": "Notes", "key": "NOT", "lead": "eva" } });
        on.data(&whole("projectCreate"), project).await;
        let input = json!({ "project": "NOT", "title": "One", "estimate": 3, "assignee": "eva", "due": "2030-01-02" });
        on.data(&whole("issueCreate"), json!({ "input": input }))
            .await;
        let edit = whole("issueEdit");
        Issue { on, edit }
    }

    async fn change(&self, input: Value) -> Value {
        let variables = json!({ "key": "NOT-1", "input": input });
        let mut data = self.on.data(&self.edit, variables).await;
        data["issueEdit"].take()
    }
}

#[actix_web::test]
async fn left_out_stays_null_empties_and_a_value_sets() {
    let tmp = tempfile::tempdir().unwrap();
    let issue = Issue::at(tmp.path()).await;
    let seen = |issue: &Value| {
        json!([
            issue["title"],
            issue["estimate"],
            issue["assignee"],
            issue["due"]
        ])
    };
    let kept = issue.change(json!({ "title": "Two" })).await;
    assert_eq!(seen(&kept), json!(["Two", 3, "eva", "2030-01-02"]));
    let emptied = issue
        .change(json!({ "estimate": null, "assignee": null }))
        .await;
    assert_eq!(seen(&emptied), json!(["Two", null, null, "2030-01-02"]));
    let set = issue.change(json!({ "estimate": 5, "due": null })).await;
    assert_eq!(seen(&set), json!(["Two", 5, null, null]));
}

#[actix_web::test]
async fn an_input_written_in_the_document_means_the_same() {
    let tmp = tempfile::tempdir().unwrap();
    let issue = Issue::at(tmp.path()).await;
    let query = "mutation { issueEdit(key: \"NOT-1\", input: { due: null }) { estimate due } }";
    let answer = issue.on.data(query, json!({})).await;
    assert_eq!(answer["issueEdit"], json!({ "estimate": 3, "due": null }));
}

#[actix_web::test]
async fn a_refused_change_says_why_and_what_the_schema_lacks_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let issue = Issue::at(tmp.path()).await;
    let bad = json!({ "key": "NOT-1", "input": { "due": "tomorrow" } });
    let answer = issue.on.ask_as("eva", &issue.edit, bad).await;
    let error = &answer["errors"][0];
    assert_eq!(error["extensions"]["status"], 422, "{error}");
    assert!(!error["message"].as_str().unwrap().starts_with("HTTP"));
    let unknown = json!({ "key": "NOT-1", "input": { "colour": "red" } });
    let answer = issue.on.ask_as("eva", &issue.edit, unknown).await;
    assert_eq!(answer["errors"][0]["extensions"], Value::Null, "{answer}");
}
