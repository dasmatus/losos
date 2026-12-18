//! A component's props, checked against its entry in the component table.

use super::Writer;
use crate::components::{Component, Prop};
use markdown::mdast::{AttributeContent, AttributeValue, Node};
use std::collections::BTreeMap;

impl Writer<'_> {
    /// The element's props, checked against its table entry: None, with a
    /// problem, when a required one is missing.
    pub(super) fn props(
        &mut self,
        node: &Node,
        component: &Component,
    ) -> Option<BTreeMap<String, String>> {
        let mut props = BTreeMap::new();
        for a in Self::jsx_attributes(node).into_iter().flatten() {
            match a {
                AttributeContent::Expression(_) => {
                    self.problem(
                        node,
                        format!("<{}>: spread props are not allowed", component.name),
                    );
                }
                AttributeContent::Property(p) => {
                    let Some(kind) = component.prop(&p.name) else {
                        self.problem(node, format!("<{}> has no prop {}", component.name, p.name));
                        continue;
                    };
                    let value = match (&p.value, kind) {
                        (None, Prop::Flag) => String::new(),
                        (None, _) => {
                            self.problem(
                                node,
                                format!("<{}>: {} needs a value", component.name, p.name),
                            );
                            continue;
                        }
                        (Some(AttributeValue::Expression(_)), _) => {
                            self.problem(
                                node,
                                format!(
                                    "<{}>: {} must be a string in quotes, not an expression",
                                    component.name, p.name
                                ),
                            );
                            continue;
                        }
                        (Some(AttributeValue::Literal(_)), Prop::Flag) => {
                            self.problem(
                                node,
                                format!("<{}>: {} takes no value", component.name, p.name),
                            );
                            continue;
                        }
                        (Some(AttributeValue::Literal(v)), kind) => {
                            if !kind.accepts(v) {
                                let wants = match kind {
                                    Prop::Choice(words) => format!("one of {}", words.join(", ")),
                                    Prop::Number => "a whole number from 1 to 1000".to_string(),
                                    _ => "a date written YYYY-MM-DD".to_string(),
                                };
                                self.problem(
                                    node,
                                    format!("<{}>: {} is {wants}", component.name, p.name),
                                );
                                continue;
                            }
                            v.clone()
                        }
                    };
                    props.insert(p.name.clone(), value);
                }
            }
        }
        for r in component.required {
            if !props.contains_key(*r) {
                self.problem(node, format!("<{}> needs {}", component.name, r));
                return None;
            }
        }
        Some(props)
    }

    /// The name of a JSX element; None for any other node.
    pub(crate) fn jsx_name(node: &Node) -> Option<&str> {
        match node {
            Node::MdxJsxFlowElement(e) => e.name.as_deref(),
            Node::MdxJsxTextElement(e) => e.name.as_deref(),
            _ => None,
        }
    }

    /// The attributes of a JSX element; None for any other node.
    pub(crate) fn jsx_attributes(node: &Node) -> Option<&Vec<AttributeContent>> {
        match node {
            Node::MdxJsxFlowElement(e) => Some(&e.attributes),
            Node::MdxJsxTextElement(e) => Some(&e.attributes),
            _ => None,
        }
    }
}
