//! Document templates in the store: LosOS Office `.tmplt` files laid out
//! after national standards for letters and for academic work.
//!
//! Each template is checked in beside this file (`templates/<slug>.tmplt`)
//! and compiled into lososd, so the catalogue needs no network. Installing
//! one copies it into the person's LosOS Cloud under `Templates/<region>/`
//! ([`install`]); a copy already there is kept, never overwritten.

pub mod install;
mod rows;

use super::{StoreItem, StoreKind, StoreList};

/// Every template the store offers, in catalogue order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    Din5008FormB,
    Din5008FormA,
    OenormA1080,
    Stn016910Letter,
    Stn016910Application,
    Csn016910Letter,
    UsBlockLetter,
    UsMemo,
    UkBusinessLetter,
    StnIso7144Thesis,
    CsnIso7144Thesis,
    Apa7Student,
    Mla9Paper,
}

/// Whether a template is for letters to offices and businesses or for
/// academic work. The UI groups by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Letters,
    Academic,
}

impl Family {
    /// The store item's `category`.
    pub fn as_str(self) -> &'static str {
        match self {
            Family::Letters => "letters",
            Family::Academic => "academic",
        }
    }
}

/// One catalogue row, as plain data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub region: &'static str,
    pub family: Family,
    pub body: &'static str,
}

impl Template {
    /// All templates, in the order the catalogue lists them.
    pub fn all() -> [Template; 13] {
        [
            Template::Din5008FormB,
            Template::Din5008FormA,
            Template::OenormA1080,
            Template::Stn016910Letter,
            Template::Stn016910Application,
            Template::Csn016910Letter,
            Template::UsBlockLetter,
            Template::UsMemo,
            Template::UkBusinessLetter,
            Template::StnIso7144Thesis,
            Template::CsnIso7144Thesis,
            Template::Apa7Student,
            Template::Mla9Paper,
        ]
    }

    /// The template's catalogue row.
    pub fn entry(self) -> Entry {
        let (slug, name, summary, region, family, body) = self.row();
        Entry {
            slug,
            name,
            summary,
            region,
            family,
            body,
        }
    }

    /// The template a store id names, if any.
    pub fn from_id(id: &str) -> Option<Template> {
        let slug = id.strip_prefix("template:losos:")?;
        Template::all().into_iter().find(|t| t.entry().slug == slug)
    }

    /// The template as a store row.
    pub fn item(self) -> StoreItem {
        let e = self.entry();
        StoreItem {
            id: format!("template:losos:{}", e.slug),
            kind: StoreKind::Template,
            name: e.name.into(),
            summary: e.summary.into(),
            source: "LosOS community templates".into(),
            publisher: e.region.into(),
            verified: Some(true),
            category: Some(e.family.as_str().into()),
            install_ref: format!("templates/{}.tmplt", e.slug),
            icon_url: None,
        }
    }

    /// The folder and file name an install writes in LosOS Cloud.
    pub fn cloud_path(self) -> (String, String) {
        let e = self.entry();
        (
            format!("Templates/{}", e.region),
            format!("{}.tmplt", e.name),
        )
    }
}

impl Template {
    /// `GET /api/store/templates`.
    pub fn catalogue() -> StoreList {
        let items: Vec<StoreItem> = Template::all().into_iter().map(Template::item).collect();
        StoreList {
            kind: Some(StoreKind::Template),
            total: items.len(),
            gate: None,
            items,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_has_a_unique_slug_and_reads_back_from_its_id() {
        let mut slugs: Vec<&str> = Template::all().iter().map(|t| t.entry().slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), Template::all().len());
        for t in Template::all() {
            assert_eq!(Template::from_id(&t.item().id), Some(t));
        }
        assert_eq!(Template::from_id("template:losos:nope"), None);
    }

    #[test]
    fn every_template_is_mdx_that_names_its_standard() {
        for t in Template::all() {
            let body = t.entry().body;
            assert!(
                body.starts_with("---\n"),
                "{} has no front matter",
                t.entry().slug
            );
            assert!(
                body.contains("\nstandard: "),
                "{} names no standard",
                t.entry().slug
            );
            let page = losos_mdx::render(body, losos_mdx::Flavour::Mdx, &losos_mdx::Plain)
                .expect("the template reads as MDX");
            assert!(
                page.problems.is_empty(),
                "{}: {:?}",
                t.entry().slug,
                page.problems
            );
            assert!(
                page.properties.is_some(),
                "{}: {:?}",
                t.entry().slug,
                page.properties_error
            );
        }
    }
}
