//! The sentence each kind of LosOS Repos event says in its repository's
//! room: a push, a pull request, an issue or a check's status.

use super::{esc, field, short};
use serde_json::Value;

/// A line of text, its HTML and the page it links to.
pub(super) type Said = (String, String, String);

/// One event, with the repository's page and the way to name a person.
pub(super) struct Wording<'a> {
    pub(super) event: &'a Value,
    pub(super) page: String,
    pub(super) who: &'a dyn Fn(&str) -> String,
}

impl Wording<'_> {
    /// A person's chat address, as text and as a link.
    fn person(&self, login: &str) -> (String, String) {
        let id = (self.who)(login);
        let html = format!(
            "<a href=\"https://matrix.to/#/{}\">{}</a>",
            esc(&id),
            esc(&id)
        );
        (id, html)
    }

    /// What the event says, or `None` for one nobody needs to read.
    pub(super) fn said(&self) -> Option<Said> {
        match field(self.event, "kind") {
            "push" => self.push(),
            "pull_request" => self.pull_request(),
            "issue" => self.issue(),
            "status" => self.status(),
            _ => None,
        }
    }

    fn push(&self) -> Option<Said> {
        let reference = field(self.event, "ref");
        let after = field(self.event, "after");
        let (pusher, pusher_html) = self.person(field(self.event, "pusher"));
        let what = if let Some(tag) = reference.strip_prefix("refs/tags/") {
            format!("tagged {tag}")
        } else {
            format!("pushed to {}", reference.strip_prefix("refs/heads/")?)
        };
        Some((
            format!("{pusher} {what}: {}", short(after)),
            format!(
                "{pusher_html} {}: <code>{}</code>",
                esc(&what),
                esc(short(after))
            ),
            format!("{}/commits", self.page),
        ))
    }

    fn pull_request(&self) -> Option<Said> {
        let number = self.event.get("number").and_then(Value::as_i64)?;
        let title = field(self.event, "title");
        let actor = match field(self.event, "actor") {
            "" => field(self.event, "author"),
            actor => actor,
        };
        let did = match field(self.event, "action") {
            "opened" => "opened",
            "closed" => "closed",
            "reopened" => "reopened",
            "merged" => "merged",
            "reviewed" => "reviewed",
            "commented" => "commented on",
            "synchronize" => "pushed to",
            _ => return None,
        };
        let (actor, actor_html) = self.person(actor);
        let link = format!("{}/pulls/{number}", self.page);
        Some((
            format!("{actor} {did} pull request #{number}: {title}"),
            format!(
                "{actor_html} {did} <a href=\"{}\">pull request #{number}</a>: {}",
                esc(&link),
                esc(title)
            ),
            link,
        ))
    }

    fn issue(&self) -> Option<Said> {
        let number = self.event.get("number").and_then(Value::as_i64)?;
        let title = field(self.event, "title");
        let did = match field(self.event, "action") {
            "opened" => "opened",
            "closed" => "closed",
            "reopened" => "reopened",
            "commented" => "commented on",
            _ => return None,
        };
        let name = match field(self.event, "key") {
            "" => format!("issue #{number}"),
            key => format!("issue {key}"),
        };
        let (author, author_html) = self.person(field(self.event, "author"));
        Some((
            format!("{author} {did} {name}: {title}"),
            format!("{author_html} {did} {}: {}", esc(&name), esc(title)),
            self.page.clone(),
        ))
    }

    fn status(&self) -> Option<Said> {
        let did = match field(self.event, "state") {
            "success" => "passed",
            "failure" => "failed",
            "error" => "could not run",
            _ => return None,
        };
        let (context, sha) = (field(self.event, "context"), field(self.event, "sha"));
        let description = field(self.event, "description");
        let tail = if description.is_empty() {
            String::new()
        } else {
            format!(": {description}")
        };
        Some((
            format!("{context} {did} on {}{tail}", short(sha)),
            format!(
                "{} {did} on <code>{}</code>{}",
                esc(context),
                esc(short(sha)),
                esc(&tail)
            ),
            format!("{}/commits", self.page),
        ))
    }
}
