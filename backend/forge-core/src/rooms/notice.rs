//! The sentence each kind of LosOS Repos event says in its repository's
//! room: a push, a pull request, an issue or a check's status.

use super::RoomNames;
use alloc::format;
use alloc::string::String;
use serde_json::Value;

/// A line of text, its HTML and the page it links to.
type Said = (String, String, String);

/// One notice for a room: plain text and the same as HTML.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Notice {
    text: String,
    html: String,
}

/// One event, with the repository's page and the way to name a person.
pub struct Wording<'a> {
    event: &'a Value,
    page: String,
    who: &'a dyn Fn(&str) -> String,
}

impl Wording<'_> {
    /// What a LosOS Repos event says in its repository's room, or `None` for
    /// an event nobody needs to read there. `who` turns a login into a chat
    /// address ([`RoomNames::address`]); `base` is `https://<box>`.
    pub fn notice(event: &Value, base: &str, who: &dyn Fn(&str) -> String) -> Option<Notice> {
        let owner = Self::text(event, "owner");
        let repo = Self::text(event, "repo");
        if !RoomNames::is_plain(owner) || !RoomNames::is_plain(repo) {
            return None;
        }
        let page = format!("{base}/repos/{owner}/{repo}");
        let (text, html, link) = Wording { event, page, who }.said()?;
        Some(Notice {
            text: format!("{text}\n{link}"),
            html,
        })
    }

    fn text<'v>(event: &'v Value, name: &str) -> &'v str {
        event.get(name).and_then(Value::as_str).unwrap_or("")
    }

    fn field(&self, name: &str) -> &str {
        Self::text(self.event, name)
    }

    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    fn short(sha: &str) -> &str {
        sha.get(..7).unwrap_or(sha)
    }

    /// A person's chat address, as text and as a link.
    fn person(&self, login: &str) -> (String, String) {
        let id = (self.who)(login);
        let html = format!(
            "<a href=\"https://matrix.to/#/{}\">{}</a>",
            Self::escape(&id),
            Self::escape(&id)
        );
        (id, html)
    }

    /// What the event says, or `None` for one nobody needs to read.
    fn said(&self) -> Option<Said> {
        match self.field("kind") {
            "push" => self.push(),
            "pull_request" => self.pull_request(),
            "issue" => self.issue(),
            "status" => self.status(),
            _ => None,
        }
    }

    fn push(&self) -> Option<Said> {
        let reference = self.field("ref");
        let after = self.field("after");
        let (pusher, pusher_html) = self.person(self.field("pusher"));
        let what = if let Some(tag) = reference.strip_prefix("refs/tags/") {
            format!("tagged {tag}")
        } else {
            format!("pushed to {}", reference.strip_prefix("refs/heads/")?)
        };
        Some((
            format!("{pusher} {what}: {}", Self::short(after)),
            format!(
                "{pusher_html} {}: <code>{}</code>",
                Self::escape(&what),
                Self::escape(Self::short(after))
            ),
            format!("{}/commits", self.page),
        ))
    }

    fn pull_request(&self) -> Option<Said> {
        let number = self.event.get("number").and_then(Value::as_i64)?;
        let title = self.field("title");
        let actor = match self.field("actor") {
            "" => self.field("author"),
            actor => actor,
        };
        let did = match self.field("action") {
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
                Self::escape(&link),
                Self::escape(title)
            ),
            link,
        ))
    }

    fn issue(&self) -> Option<Said> {
        let number = self.event.get("number").and_then(Value::as_i64)?;
        let title = self.field("title");
        let did = match self.field("action") {
            "opened" => "opened",
            "closed" => "closed",
            "reopened" => "reopened",
            "commented" => "commented on",
            _ => return None,
        };
        let name = match self.field("key") {
            "" => format!("issue #{number}"),
            key => format!("issue {key}"),
        };
        let (author, author_html) = self.person(self.field("author"));
        Some((
            format!("{author} {did} {name}: {title}"),
            format!(
                "{author_html} {did} {}: {}",
                Self::escape(&name),
                Self::escape(title)
            ),
            self.page.clone(),
        ))
    }

    fn status(&self) -> Option<Said> {
        let did = match self.field("state") {
            "success" => "passed",
            "failure" => "failed",
            "error" => "could not run",
            _ => return None,
        };
        let (context, sha) = (self.field("context"), self.field("sha"));
        let description = self.field("description");
        let tail = if description.is_empty() {
            String::new()
        } else {
            format!(": {description}")
        };
        Some((
            format!("{context} {did} on {}{tail}", Self::short(sha)),
            format!(
                "{} {did} on <code>{}</code>{}",
                Self::escape(context),
                Self::escape(Self::short(sha)),
                Self::escape(&tail)
            ),
            format!("{}/commits", self.page),
        ))
    }
}

#[cfg(test)]
mod tests;
