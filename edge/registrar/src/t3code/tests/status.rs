use std::path::PathBuf;

use serde_json::{json, Value};

use crate::identity::random_hex;
use crate::t3code::status::{Share, T3View};

/// A folder of its own for one test.
fn folder() -> PathBuf {
    let name = random_hex(8).expect("random bytes");
    let folder = std::env::temp_dir().join(format!("losos-t3code-{name}"));
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}

async fn told(written: &str) -> Value {
    let folder = folder();
    let file = folder.join("status.json");
    std::fs::write(&file, written).expect("write");
    let view = T3View::new(Some(&file), Share::new(Some((37, 4)), 2)).await;
    std::fs::remove_dir_all(&folder).expect("clean up");
    serde_json::to_value(view).expect("json")
}

fn view(state: &str, code: Option<&str>) -> Value {
    json!({
        "hosted": true, "state": state, "code": code,
        "box": { "load": 37, "loadAgeSeconds": 4, "sessions": 2 },
    })
}

#[tokio::test]
async fn a_code_is_passed_on_only_in_its_shape_and_while_it_is_waited_for() {
    let waits = told(r#"{"state":"waiting","code":"BGBW-7HGW"}"#).await;
    assert_eq!(waits, view("waiting", Some("BGBW-7HGW")));
    let link = told(r#"{"state":"waiting","code":"https://bad.example"}"#).await;
    assert_eq!(link, view("waiting", None));
    let done = told(r#"{"state":"connected","code":"BGBW-7HGW"}"#).await;
    assert_eq!(done, view("connected", None));
}

#[tokio::test]
async fn a_file_that_says_nothing_reads_as_starting() {
    for written in ["", "{", r#"{"state":"dancing"}"#] {
        assert_eq!(told(written).await, view("starting", None), "{written}");
    }
    let none = T3View::new(None, Share::new(None, 0)).await;
    let none = serde_json::to_value(none).expect("json");
    assert_eq!(none["state"], "starting");
    assert_eq!(none["box"]["load"], Value::Null);
}

#[tokio::test]
async fn a_link_in_place_of_the_file_is_not_followed() {
    let folder = folder();
    let secret = folder.join("elsewhere.json");
    std::fs::write(&secret, r#"{"state":"connected"}"#).expect("write");
    let link = folder.join("status.json");
    std::os::unix::fs::symlink(&secret, &link).expect("link");
    let view = T3View::new(Some(&link), Share::new(None, 0)).await;
    std::fs::remove_dir_all(&folder).expect("clean up");
    let view = serde_json::to_value(view).expect("json");
    assert_eq!(view["state"], "starting");
}
