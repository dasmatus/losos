//! A query, read out of its XML and run over rows.

use super::{HttpDate, Matcher, Row};
use crate::util::Href;
use crate::xml::{Element, Name, Namespace, PropRequest};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

/// Anything a search can look at.
pub trait Searched {
    fn row(&self) -> Row<'_>;
}

/// The parsed query.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(props, scope, limit))]
pub struct Query {
    props: PropRequest,
    scope: String,
    depth_one: bool,
    cond: Option<Element>,
    order: Vec<(Name, bool)>,
    limit: usize,
    offset: usize,
}

impl Query {
    /// Most results one search returns.
    const fn most() -> usize {
        10_000
    }

    /// The query of the person signed in as `login`; `clean` normalises a
    /// path below their home, or refuses it.
    ///
    /// # Errors
    /// Why the body is not a query of theirs, in words.
    pub fn read(
        root: &Element,
        login: &str,
        clean: impl Fn(&str) -> Option<String>,
    ) -> Result<Query, String> {
        let dav = Namespace::Dav.uri();
        if !root.is(dav, "searchrequest") {
            return Err("not a searchrequest".into());
        }
        let basic = root
            .child(dav, "basicsearch")
            .ok_or("only basicsearch is supported")?;
        let props = basic
            .find(&[(dav, "select"), (dav, "prop")])
            .map_or_else(PropRequest::everything, |prop| {
                PropRequest::Props(prop.names())
            });
        let from = basic
            .find(&[(dav, "from"), (dav, "scope")])
            .ok_or("no scope")?;
        let scope = Self::scope_of(from, login, clean)?;
        let order = basic.child(dav, "orderby").map_or_default(Self::order);
        let limit = basic.child(dav, "limit");
        let number = |space: Namespace, local: &str| {
            limit
                .and_then(|limit| limit.child(space.uri(), local))
                .and_then(|number| number.deep_text().parse().ok())
        };
        Ok(Query {
            props,
            scope,
            depth_one: from
                .child(dav, "depth")
                .is_some_and(|depth| depth.deep_text() == "1"),
            cond: basic
                .child(dav, "where")
                .and_then(|condition| condition.children().first().cloned()),
            order,
            limit: number(Namespace::Dav, "nresults")
                .unwrap_or(Self::most())
                .min(Self::most()),
            offset: number(Namespace::Nc, "firstresult").unwrap_or(0),
        })
    }

    /// The folder a `<d:scope>` names: `/files/<login>/sub`, with or
    /// without the `/remote.php/dav` prefix.
    fn scope_of(
        from: &Element,
        login: &str,
        clean: impl Fn(&str) -> Option<String>,
    ) -> Result<String, String> {
        let href = from
            .child(Namespace::Dav.uri(), "href")
            .map_or_default(Element::deep_text);
        let href = Href::decode(&href).unwrap_or(href);
        let href = href
            .split_once("/files/")
            .map(|(_, rest)| rest)
            .ok_or("the scope is not a files path")?;
        let (owner, rest) = href.split_once('/').unwrap_or((href, ""));
        if owner.trim_end_matches('/') != login {
            return Err("not your files".into());
        }
        clean(rest).ok_or_else(|| "bad scope".into())
    }

    /// The properties to sort by, each with whether it descends.
    fn order(by: &Element) -> Vec<(Name, bool)> {
        let dav = Namespace::Dav.uri();
        by.children_named(dav, "order")
            .filter_map(|order| {
                let name = Matcher::property(order)?;
                Some((name, order.child(dav, "descending").is_some()))
            })
            .collect()
    }

    /// Run the query over a set of entries.
    #[must_use]
    pub fn run<Entry: Searched>(&self, entries: Vec<Entry>, http_date: HttpDate) -> Vec<Entry> {
        let matcher = Matcher::new(http_date);
        let mut hits: Vec<Entry> = entries
            .into_iter()
            .filter(|entry| {
                let row = entry.row();
                let in_scope = !self.depth_one || row.parent() == Some(self.scope.as_str());
                in_scope
                    && self
                        .cond
                        .as_ref()
                        .is_none_or(|condition| matcher.matches(&row, condition))
            })
            .collect();
        if !self.order.is_empty() {
            hits.sort_by(|left, right| self.compare(&left.row(), &right.row()));
        }
        hits.into_iter()
            .skip(self.offset)
            .take(self.limit)
            .collect()
    }

    fn compare(&self, left: &Row<'_>, right: &Row<'_>) -> Ordering {
        for (name, descending) in &self.order {
            let order = left
                .value(name)
                .partial_cmp(&right.value(name))
                .unwrap_or(Ordering::Equal);
            let order = if *descending { order.reverse() } else { order };
            if !order.is_eq() {
                return order;
            }
        }
        Ordering::Equal
    }
}

#[cfg(test)]
mod tests;
