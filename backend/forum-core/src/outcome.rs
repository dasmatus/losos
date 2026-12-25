//! What a form did, carried back to its page in the address.

use crate::error::Result;
use alloc::{
    borrow::ToOwned,
    format,
    string::{String, ToString},
};
use url::form_urlencoded;

/// What the page says about the form before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// `saved` or `removed`.
    Done(String),
    /// Why it did not happen.
    Failed(String),
}

impl Outcome {
    /// `to` with the outcome for the page to show.
    #[must_use]
    pub fn address(to: &str, result: Result<&str>) -> String {
        let (path, anchor) = to.split_once('#').unwrap_or((to, ""));
        let query = match result {
            Ok(done) => format!("done={done}"),
            Err(error) => format!(
                "failed={}",
                form_urlencoded::byte_serialize(error.to_string().as_bytes()).collect::<String>()
            ),
        };
        let anchor = if anchor.is_empty() {
            String::new()
        } else {
            format!("#{anchor}")
        };
        format!("{path}?{query}{anchor}")
    }

    /// The outcome a page's query carries, the last one if there are more.
    /// Its text is anybody's, so it is cut short and kept on one line.
    #[must_use]
    pub fn read(query: &str) -> Option<Outcome> {
        let mut outcome = None;
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            match &*key {
                "done" if matches!(&*value, "saved" | "removed") => {
                    outcome = Some(Outcome::Done((*value).to_owned()));
                }
                "failed" => {
                    let detail = value
                        .chars()
                        .filter(|letter| !letter.is_control())
                        .take(300)
                        .collect();
                    outcome = Some(Outcome::Failed(detail));
                }
                _ => {}
            }
        }
        outcome
    }
}

#[test]
fn an_outcome_survives_the_way_back() {
    let to = Outcome::address("/forum/t/1#p2", Ok("saved"));
    assert_eq!(to, "/forum/t/1?done=saved#p2");
    assert_eq!(
        Outcome::read("done=saved"),
        Some(Outcome::Done("saved".into()))
    );
    let to = Outcome::address("/forum/", Err(crate::error::Error::Invalid("a & b".into())));
    assert_eq!(to, "/forum/?failed=a+%26+b");
    assert_eq!(
        Outcome::read("failed=a+%26+b%0A"),
        Some(Outcome::Failed("a & b".into()))
    );
}

#[test]
fn a_query_cannot_make_up_an_outcome() {
    assert_eq!(Outcome::read(""), None);
    assert_eq!(Outcome::read("done=anything&page=2"), None);
    let Some(Outcome::Failed(detail)) = Outcome::read(&format!("failed={}", "x".repeat(900)))
    else {
        panic!("no outcome");
    };
    assert_eq!(detail.len(), 300);
}
