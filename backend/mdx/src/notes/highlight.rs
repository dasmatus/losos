//! ==highlights==: text between two markers on one line, which may hold
//! other inline nodes, becomes a `losos:mark` element.

use super::pass::{merge_text, push_text, text_el, MARK};
use markdown::mdast::{Node, Text};

/// Text split at every `==`, the markers kept apart.
pub(super) enum Item {
    Node(Node),
    Marker,
}

impl Item {
    /// ==highlight==, which may hold other inline nodes.
    pub(super) fn highlights(children: Vec<Node>) -> Vec<Node> {
        if !children
            .iter()
            .any(|n| matches!(n, Node::Text(t) if t.value.contains("==")))
        {
            return children;
        }
        let mut items: Vec<Item> = Vec::new();
        for n in children {
            match n {
                Node::Text(t) if t.value.contains("==") => {
                    let mut rest = t.value.as_str();
                    while let Some(at) = rest.find("==") {
                        if at > 0 {
                            items.push(Item::Node(Node::Text(Text {
                                value: rest[..at].to_owned(),
                                position: None,
                            })));
                        }
                        items.push(Item::Marker);
                        rest = &rest[at + 2..];
                    }
                    if !rest.is_empty() {
                        items.push(Item::Node(Node::Text(Text {
                            value: rest.to_owned(),
                            position: None,
                        })));
                    }
                }
                other => items.push(Item::Node(other)),
            }
        }
        let starts_solid = |i: Option<&Item>| match i {
            Some(Item::Node(Node::Text(t))) => {
                t.value.chars().next().is_some_and(|c| !c.is_whitespace())
            }
            Some(Item::Node(Node::Break(_)) | Item::Marker) | None => false,
            Some(Item::Node(_)) => true,
        };
        let ends_solid = |i: Option<&Item>| match i {
            Some(Item::Node(Node::Text(t))) => {
                t.value.chars().last().is_some_and(|c| !c.is_whitespace())
            }
            Some(Item::Node(Node::Break(_)) | Item::Marker) | None => false,
            Some(Item::Node(_)) => true,
        };
        let mut out: Vec<Node> = Vec::new();
        let mut i = 0;
        while i < items.len() {
            if let Item::Marker = items[i] {
                if starts_solid(items.get(i + 1)) {
                    // The nearest closing marker on the same line.
                    let mut j = i + 1;
                    let mut close = None;
                    while j < items.len() {
                        match &items[j] {
                            Item::Marker if ends_solid(items.get(j - 1)) => {
                                close = Some(j);
                                break;
                            }
                            Item::Node(Node::Break(_)) => break,
                            _ => {}
                        }
                        j += 1;
                    }
                    if let Some(j) = close {
                        let inner: Vec<Node> = items
                            .drain(i + 1..j)
                            .map(|it| match it {
                                Item::Node(n) => n,
                                Item::Marker => Node::Text(Text {
                                    value: "==".into(),
                                    position: None,
                                }),
                            })
                            .collect();
                        // items[i] is the opener, items[i+1] now the closer.
                        items.remove(i + 1);
                        out.push(text_el(MARK, vec![], merge_text(inner), None));
                        i += 1;
                        continue;
                    }
                }
                push_text(&mut out, "==");
                i += 1;
                continue;
            }
            if let Item::Node(n) = std::mem::replace(&mut items[i], Item::Marker) {
                out.push(n);
            }
            i += 1;
        }
        merge_text(out)
    }
}
