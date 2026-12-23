//! An engine that answers from a list and remembers what it was asked.

use std::future::{ready, Future};
use std::sync::Mutex;

use serde_json::Value;

use super::{Ask, Engine, EngineError, Reply};

/// Answers in the order given; asking for more than that is a failure.
#[derive(Default)]
pub(crate) struct Fake {
    answers: Mutex<Vec<Reply>>,
    asked: Mutex<Vec<Ask>>,
}

impl Fake {
    /// An engine that gives these answers, first to last.
    pub(crate) fn answering(answers: &[(u16, Value)]) -> Self {
        let replies = answers.iter().rev().map(|(status, body)| Reply {
            status: *status,
            body: body.to_string().into_bytes(),
        });
        Self {
            answers: Mutex::new(replies.collect()),
            asked: Mutex::default(),
        }
    }

    /// What it was asked, in order.
    pub(crate) fn asked(&self) -> Vec<Ask> {
        self.asked.lock().expect("asked").clone()
    }

    /// The method and path of each call, in order.
    pub(crate) fn calls(&self) -> Vec<String> {
        self.asked()
            .iter()
            .map(|ask| format!("{} {}", ask.method, ask.path))
            .collect()
    }
}

impl Engine for Fake {
    fn send(&self, ask: Ask) -> impl Future<Output = Result<Reply, EngineError>> + Send {
        self.asked.lock().expect("asked").push(ask);
        let answer = self.answers.lock().expect("answers").pop();
        ready(answer.ok_or_else(|| EngineError::Unreachable("no answer left".into())))
    }
}
