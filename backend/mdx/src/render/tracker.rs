//! `<Issue>` and `<Board>`: LosOS Repos's issues in a document. The HTML
//! here is what a page with no script shows, a link to the issue or to
//! the filtered list, with the props as `data-*` for a page that draws
//! them live. Nothing is fetched here.

use super::{escape, Writer};
use markdown::mdast::Node;
use std::collections::BTreeMap;

mod keys;

use keys::{Key, Query, States, Word};

/// A component's props, as `render::Writer::props` checked them.
type Props = BTreeMap<String, String>;

impl<'a> Writer<'a> {
    /// `<Issue>` and `<Board>`; false for any other element.
    pub(super) fn tracker_element(
        &mut self,
        name: &str,
        node: &'a Node,
        props: &Props,
        flow: bool,
    ) -> bool {
        match name {
            "Issue" => self.issue(node, props, flow),
            "Board" => self.board(node, props),
            _ => return false,
        }
        true
    }

    /// `<Issue id>`: a link to the issue, named by its key.
    fn issue(&mut self, node: &'a Node, props: &Props, flow: bool) {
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
    fn board(&mut self, node: &'a Node, props: &Props) {
        let get = |key: &str| props.get(key).map(String::as_str).unwrap_or_default();
        let projects: Vec<String> = get("project")
            .split(',')
            .filter_map(|project| Key(project).project())
            .collect();
        let mut query = Query(String::new());
        let path = match projects.as_slice() {
            [one] => format!("/repos/issues/p/{one}"),
            many => {
                query.push("project", &many.join(","));
                "/repos/issues/all".to_string()
            }
        };
        query.push("category", &States(get("state")).categories());
        for key in ["assignee", "label", "q"] {
            query.push(key, get(key));
        }
        if get("layout") == "board" {
            query.push("layout", "board");
        }
        let mut attrs = vec![("class", "mdx-board".to_string())];
        for (key, value) in props {
            attrs.push((Self::board_data(key), value.clone()));
        }
        self.open("div", node, &attrs);
        self.raw(&format!(
            "<a class=\"mdx-board-link\" href=\"{}{}\">",
            escape(&path),
            escape(&query.0)
        ));
        let title = match get("title") {
            "" if projects.is_empty() => Word::Issues.of(self.lang).to_string(),
            "" => format!("{} {}", Word::Issues.of(self.lang), projects.join(", ")),
            title => title.to_string(),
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
