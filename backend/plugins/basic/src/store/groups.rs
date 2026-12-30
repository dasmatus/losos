//! The services sorted by what they are for, in the order of
//! admin-ui/app/src/store/service-groups.ts.

use alloc::{format, string::String, vec::Vec};
use serde_json::Value;

/// The services of one category.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Group<'a> {
    /// Its word in the list of services.
    category: &'static str,
    items: Vec<&'a Value>,
}

impl<'a> Group<'a> {
    fn categories() -> [&'static str; 9] {
        [
            "media",
            "files",
            "reading",
            "home",
            "automation",
            "monitoring",
            "databases",
            "programming",
            "other",
        ]
    }

    /// The groups that have services. A category this page does not know is
    /// Other.
    pub(super) fn sorted(items: &[&'a Value]) -> Vec<Self> {
        let of = |item: &Value| {
            Self::categories()
                .into_iter()
                .find(|category| item["category"] == *category)
                .unwrap_or("other")
        };
        Self::categories()
            .into_iter()
            .map(|category| Self {
                category,
                items: items
                    .iter()
                    .copied()
                    .filter(|item| of(item) == category)
                    .collect(),
            })
            .filter(|group| !group.items.is_empty())
            .collect()
    }

    /// Its heading in the message catalogue.
    pub(super) fn label(&self) -> String {
        format!("storeServices.group.{}", self.category)
    }
}
