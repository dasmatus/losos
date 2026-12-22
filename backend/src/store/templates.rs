//! Document templates in the store: LosOS Office `.tmplt` files laid out
//! after national standards for letters and for academic work, and
//! for a company's own invoices and letters.
//!
//! Each template is checked in beside this file (`templates/<slug>.tmplt`)
//! and compiled into lososd, so the catalogue needs no network. Installing
//! one copies it into the person's LosOS Cloud under `Templates/<region>/`
//! ([`install`]); a copy already there is kept, never overwritten.

mod dav;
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
    SkFaktura,
    CzFaktura,
    DeRechnung,
    AtRechnung,
    UkVatInvoice,
    UsInvoice,
    DeGmbhGeschaeftsbrief,
    AtGeschaeftsbrief,
    SkObchodnyList,
    CzObchodniDopis,
    UkCompanyLetter,
}

/// Whether a template is for letters to offices and businesses, for
/// academic work, or for a company's own papers (invoices, letters with
/// the details company law asks for). The UI groups by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Letters,
    Academic,
    Company,
}

impl Family {
    /// The store item's `category`.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Family::Letters => "letters",
            Family::Academic => "academic",
            Family::Company => "company",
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
    pub(crate) fn all() -> [Template; 24] {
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
            Template::SkFaktura,
            Template::CzFaktura,
            Template::DeRechnung,
            Template::AtRechnung,
            Template::UkVatInvoice,
            Template::UsInvoice,
            Template::DeGmbhGeschaeftsbrief,
            Template::AtGeschaeftsbrief,
            Template::SkObchodnyList,
            Template::CzObchodniDopis,
            Template::UkCompanyLetter,
        ]
    }

    /// The template's catalogue row.
    pub(crate) fn entry(self) -> Entry {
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
    pub(crate) fn from_id(id: &str) -> Option<Template> {
        let slug = id.strip_prefix("template:losos:")?;
        Template::all().into_iter().find(|t| t.entry().slug == slug)
    }

    /// The template as a store row.
    pub(crate) fn item(self) -> StoreItem {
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
    pub(crate) fn cloud_path(self) -> (String, String) {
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
            refreshing: false,
            unread: Vec::new(),
            items,
        }
    }
}

#[cfg(test)]
mod tests;
