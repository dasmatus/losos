use losos_states::State;
use serde_json::{Map, Value};

use super::{Job, NewJob};

#[test]
fn a_column_that_holds_no_object_reads_as_empty() {
    assert_eq!(Job::object(r#"{"os":"linux"}"#)["os"], "linux");
    for text in ["", "null", "[1]", "{"] {
        assert!(Job::object(text).is_empty(), "{text}");
    }
}

#[test]
fn a_job_that_never_runs_is_named_by_its_key() {
    let none = Map::new();
    let job = NewJob::bare("build", State::Skipped, &none);
    assert_eq!(
        (job.key(), job.name(), job.placement()),
        ("build", "build", "")
    );
    assert_eq!(*job.payload(), Value::Null);
}
