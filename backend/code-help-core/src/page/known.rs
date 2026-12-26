//! What may be placed on a page: its own blocks, listed beside the web UI's
//! pages, and the elements of every document.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_mdx::page::{PageSpec, Registry};
use losos_mdx::Element;

use super::{PageHelp, Part, Takes};

impl PageHelp<'_> {
    fn registry() -> Option<Registry> {
        let json = include_str!("../../../../admin-ui/app/src/pages/blocks.json");
        Registry::from_json(json).ok()
    }

    /// A page's entry in the list of pages.
    pub(crate) fn spec(id: &str) -> Option<PageSpec> {
        Self::registry()?.page(id).cloned()
    }

    /// The page's blocks first, then the elements.
    pub(super) fn parts(&self) -> Vec<Part> {
        let blocks = self.page.iter().flat_map(|page| &page.blocks);
        let blocks = blocks.map(|(name, block)| Part {
            name: name.clone(),
            about: format!("pages.block.{name}"),
            props: block
                .props
                .iter()
                .map(|(prop, spec)| (prop.clone(), Takes::block(&spec.kind)))
                .collect(),
            needed: block
                .props
                .iter()
                .filter(|(_, spec)| spec.required)
                .map(|(prop, _)| prop.clone())
                .collect(),
            holds: block.children,
        });
        let elements = Element::all().iter().map(|element| Part {
            name: element.name().to_string(),
            about: format!("codeHelp.mdx.{}", element.name()),
            props: element
                .props()
                .iter()
                .map(|(prop, kind)| ((*prop).to_string(), Takes::element(*kind)))
                .collect(),
            needed: element.required().iter().map(ToString::to_string).collect(),
            holds: Part::holds(*element),
        });
        blocks.chain(elements).collect()
    }

    /// The words that describe what may be placed on any page.
    pub(crate) fn keys() -> Vec<String> {
        let elements = Element::all().iter();
        let mut keys: Vec<String> = elements
            .map(|element| format!("codeHelp.mdx.{}", element.name()))
            .collect();
        let pages = Self::registry().map(|registry| registry.pages);
        for page in pages.unwrap_or_default().values() {
            for (name, block) in &page.blocks {
                let props = block.props.keys();
                keys.push(format!("pages.block.{name}"));
                keys.extend(props.map(|prop| format!("pages.block.{name}.{prop}")));
            }
        }
        keys
    }
}
