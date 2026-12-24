//! Tests of the matrix.

use crate::workflow::matrix::Matrix;
use serde_json::json;

#[test]
fn matrix_include_and_exclude() {
    let matrix = json!({
        "os": ["ubuntu-latest", "self-hosted"],
        "node": [18, 20],
        "exclude": [{ "os": "self-hosted", "node": 18 }],
        "include": [{ "node": 20, "experimental": true }, { "os": "windows-latest", "node": 22 }],
    });
    let combos = Matrix::expand(&matrix).unwrap();
    assert_eq!(combos.len(), 4);
    assert_eq!(
        combos[0],
        json!({"os": "ubuntu-latest", "node": 18})
            .as_object()
            .unwrap()
            .clone()
    );
    assert_eq!(combos[1]["experimental"], json!(true));
    assert_eq!(combos[2]["experimental"], json!(true));
    assert_eq!(
        combos[3],
        json!({"os": "windows-latest", "node": 22})
            .as_object()
            .unwrap()
            .clone()
    );
    let only = Matrix::expand(&json!({ "include": [{ "a": 1 }, { "a": 2 }] })).unwrap();
    assert_eq!(only.len(), 2);
}
