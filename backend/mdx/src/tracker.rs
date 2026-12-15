//! `<Issue>` and `<Board>`: LosOS Repos's issues in a document. The HTML
//! here is what a page with no script shows, a link to the issue or to
//! the filtered list, with the props as `data-*` for a page that draws
//! them live. Nothing is fetched here.

use crate::render::Writer;
use markdown::mdast::Node;
use std::collections::BTreeMap;
use std::fmt::Write;

/// A component's props, as `render::Writer::props` checked them.
type Props = BTreeMap<String, String>;

/// The words the two links are written with.
#[derive(Clone, Copy)]
enum Word {
    Issue,
    Issues,
}

impl Word {
    fn of(self, lang: &str) -> &'static str {
        match (self, lang) {
            (Word::Issue, "sk") => "Úloha",
            (Word::Issues, "sk") => "Úlohy",
            (Word::Issue, _) => "Issue",
            (Word::Issues, _) => "Issues",
        }
    }
}

/// A query string, each value percent-encoded.
struct Query(String);

impl Query {
    fn push(&mut self, key: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        self.0.push(if self.0.is_empty() { '?' } else { '&' });
        self.0.push_str(key);
        self.0.push('=');
        for b in value.bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b',') {
                self.0.push(char::from(b));
            } else {
                let _ = write!(self.0, "%{b:02X}");
            }
        }
    }
}

/// What `state` names, as the tracker's categories.
struct States<'s>(&'s str);

impl States<'_> {
    fn categories(&self) -> String {
        let mut out: Vec<&str> = Vec::new();
        for word in self.0.split(',').map(str::trim) {
            let add = match word {
                "open" => vec!["active"],
                "closed" => vec!["done", "canceled"],
                "backlog" | "unstarted" | "started" | "done" | "canceled" | "active" => {
                    vec![word]
                }
                _ => Vec::new(),
            };
            for c in add {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
        }
        out.join(",")
    }
}

/// An issue's key (`LOS-12`), or a project's (`LOS`) without the number.
struct Key<'k>(&'k str);

impl Key<'_> {
    fn project(&self) -> Option<String> {
        let k = self.0.trim().to_ascii_uppercase();
        let ok = (2..=6).contains(&k.len())
            && k.starts_with(|c: char| c.is_ascii_uppercase())
            && k.bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        ok.then_some(k)
    }

    fn issue(&self) -> Option<String> {
        let (p, n) = self.0.trim().rsplit_once('-')?;
        let p = Key(p).project()?;
        let ok = !n.is_empty() && n.len() <= 9 && n.bytes().all(|b| b.is_ascii_digit());
        (ok && !n.trim_start_matches('0').is_empty()).then(|| format!("{p}-{n}"))
    }
}

impl<'a> Writer<'a> {
    /// `<Issue id>`: a link to the issue, named by its key.
    pub(crate) fn issue(&mut self, node: &'a Node, props: &Props, flow: bool) {
        let id = props.get("id").map(String::as_str).unwrap_or_default();
        let Some(key) = Key(id).issue() else {
            self.problem(
                node,
                format!("<Issue>: {id} is not an issue key like LOS-12"),
            );
            self.text(id);
            return;
        };
        if flow {
            self.raw("<p>");
        }
        let attrs = [
            ("class", "mdx-issue".to_string()),
            ("href", format!("/repos/issues/{key}")),
            ("data-issue", key.clone()),
        ];
        self.open("a", node, &attrs);
        self.text(&format!("{} {key}", Word::Issue.of(self.lang)));
        self.close("a");
        if flow {
            self.raw("</p>");
        }
    }

    /// `<Board>`: a link to the issues its props pick, on the project's
    /// page when it names one project.
    pub(crate) fn board(&mut self, node: &'a Node, props: &Props) {
        let get = |k: &str| props.get(k).map(String::as_str).unwrap_or_default();
        let projects: Vec<String> = get("project")
            .split(',')
            .filter_map(|p| Key(p).project())
            .collect();
        let mut q = Query(String::new());
        let path = match projects.as_slice() {
            [one] => format!("/repos/issues/p/{one}"),
            many => {
                q.push("project", &many.join(","));
                "/repos/issues/all".to_string()
            }
        };
        q.push("category", &States(get("state")).categories());
        for key in ["assignee", "label", "q"] {
            q.push(key, get(key));
        }
        if get("layout") == "board" {
            q.push("layout", "board");
        }
        let mut attrs = vec![("class", "mdx-board".to_string())];
        for (key, value) in props {
            attrs.push((Self::board_data(key), value.clone()));
        }
        self.open("div", node, &attrs);
        self.raw(&format!(
            "<a class=\"mdx-board-link\" href=\"{}{}\">",
            crate::render::escape(&path),
            crate::render::escape(&q.0)
        ));
        let title = match get("title") {
            "" if projects.is_empty() => Word::Issues.of(self.lang).to_string(),
            "" => format!("{} {}", Word::Issues.of(self.lang), projects.join(", ")),
            t => t.to_string(),
        };
        self.text(&title);
        self.raw("</a>");
        self.close("div");
    }

    /// The `data-*` name a `<Board>` prop is kept under.
    fn board_data(prop: &str) -> &'static str {
        match prop {
            "project" => "data-project",
            "state" => "data-state",
            "assignee" => "data-assignee",
            "label" => "data-label",
            "q" => "data-q",
            "layout" => "data-layout",
            "title" => "data-title",
            _ => "data-limit",
        }
    }
}
