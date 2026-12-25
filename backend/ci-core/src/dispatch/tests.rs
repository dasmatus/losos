//! Tests of `dispatch`.

mod events;
mod limits;
mod placement;
mod planning;
mod standing;
mod window;

use super::{JobRow, RunJobs, Standing};
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Map, Value};

/// A run's jobs, owned, for [`RunJobs`] to borrow.
struct Fixture {
    wanted: Vec<String>,
    jobs: Vec<Saved>,
}

/// One row.
struct Saved {
    key: &'static str,
    state: State,
    continue_on_error: bool,
    outputs: Map<String, Value>,
    payload: Value,
}

impl Fixture {
    /// A run of `wanted`, with a row for each of `jobs`. Ids count from 0.
    fn new(wanted: &[&str], jobs: &[(&'static str, State)]) -> Fixture {
        Fixture {
            wanted: wanted.iter().map(|key| (*key).into()).collect(),
            jobs: jobs
                .iter()
                .map(|(key, state)| Saved {
                    key,
                    state: *state,
                    continue_on_error: false,
                    outputs: Map::new(),
                    payload: Value::Null,
                })
                .collect(),
        }
    }

    /// Job `at` may fail.
    fn forgive(mut self, at: usize) -> Fixture {
        self.jobs[at].continue_on_error = true;
        self
    }

    /// Job `at` said `name` is `value`.
    fn output(mut self, at: usize, name: &str, value: &str) -> Fixture {
        self.jobs[at].outputs.insert(name.into(), json!(value));
        self
    }

    /// The first combination's `strategy.fail-fast`.
    fn fail_fast(mut self, value: &Value) -> Fixture {
        self.jobs[0].payload = json!({ "contexts": { "strategy": { "fail-fast": value } } });
        self
    }

    fn run(&self) -> RunJobs<'_> {
        RunJobs::of_rows(
            &self.wanted,
            (0..)
                .zip(&self.jobs)
                .map(|(id, job)| {
                    JobRow::build()
                        .id(id)
                        .key(job.key)
                        .state(job.state)
                        .continue_on_error(job.continue_on_error)
                        .outputs(&job.outputs)
                        .payload(&job.payload)
                        .done()
                })
                .collect(),
        )
    }

    /// Where a running run with these jobs stands.
    fn standing(&self) -> Standing {
        self.run().standing(State::Running)
    }
}
