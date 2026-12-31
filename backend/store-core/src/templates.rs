//! Document templates in the store: LosOS Office `.tmplt` files laid out
//! after national standards for letters and for academic work, and for a
//! company's own invoices and letters. Each is checked in beside this file
//! (`templates/<slug>.tmplt`) and compiled in, so the catalogue needs no
//! network.

use alloc::{format, string::String, vec::Vec};

use crate::{StoreItem, StoreKind, StoreList};

mod dav;
mod placing;
mod rows;

pub use dav::DavWrite;
pub use placing::{NotTaken, Placed, Placing};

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
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Family::Letters => "letters",
            Family::Academic => "academic",
            Family::Company => "company",
        }
    }
}

/// One catalogue row, as plain data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(slug, body))]
pub struct Entry {
    slug: &'static str,
    name: &'static str,
    summary: &'static str,
    region: &'static str,
    family: Family,
    body: &'static str,
}

impl Template {
    /// All templates, in the order the catalogue lists them.
    #[must_use]
    pub fn all() -> [Template; 24] {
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
    #[must_use]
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
    #[must_use]
    pub fn from_id(id: &str) -> Option<Template> {
        let slug = id.strip_prefix("template:losos:")?;
        Template::all()
            .into_iter()
            .find(|template| template.entry().slug == slug)
    }

    /// The template as a store row.
    #[must_use]
    pub fn item(self) -> StoreItem {
        let entry = self.entry();
        StoreItem::build()
            .id(format!("template:losos:{}", entry.slug))
            .kind(StoreKind::Template)
            .name(entry.name.into())
            .summary(entry.summary.into())
            .source("LosOS community templates".into())
            .publisher(entry.region.into())
            .author(None)
            .author_url(None)
            .verified(Some(true))
            .category(Some(entry.family.as_str().into()))
            .install_ref(format!("templates/{}.tmplt", entry.slug))
            .icon_url(None)
            .done()
    }

    /// The folder and file name an install writes in LosOS Cloud.
    #[must_use]
    pub fn cloud_path(self) -> (String, String) {
        let entry = self.entry();
        (
            format!("Templates/{}", entry.region),
            format!("{}.tmplt", entry.name),
        )
    }

    /// `GET /api/store/templates`.
    #[must_use]
    pub fn catalogue<Gate>() -> StoreList<Gate> {
        let items: Vec<StoreItem> = Template::all().into_iter().map(Template::item).collect();
        StoreList::build()
            .kind(Some(StoreKind::Template))
            .total(items.len())
            .gate(None)
            .refreshing(false)
            .unread(Vec::new())
            .items(items)
            .done()
    }
}
