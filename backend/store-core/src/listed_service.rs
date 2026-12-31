//! The services the Store offers, checked in with the box so that the list
//! is there at once and offline. `nix/store-list/update.ts` writes the file.

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use serde::Deserialize;

use crate::{StoreItem, StoreKind};

/// One service the Store offers.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[serde(deny_unknown_fields)]
#[fields(get(image, start))]
pub struct ListedService {
    /// The image without its tag, and without `docker.io/`.
    image: String,
    #[serde(default)]
    tag: Option<String>,
    name: String,
    /// The author's account on the forge with the source code.
    author: String,
    summary: String,
    /// The Store's Automation, Files and Media pages go by it.
    category: String,
    /// Which list it is from, shown as it is.
    source: String,
    /// How it starts. None for the images that `page.rs` and
    /// `modules/store/image-traits.jq` know by name.
    #[serde(default)]
    start: Option<Start>,
}

/// What an image needs to run on a box, tried on the image itself.
#[derive(Debug, Clone, Deserialize, losos_fields::Fields)]
#[serde(deny_unknown_fields)]
#[fields(get)]
pub struct Start {
    /// The port of its page: the first one to try, or the only one it takes.
    port: u16,
    #[serde(default)]
    fixed: bool,
    /// Where it keeps its data.
    folder: String,
    /// The user in the image, when it is not root.
    #[serde(default)]
    user: Option<String>,
    /// Its settings; `{port}` and `{secret}` are filled in by the box.
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    command: Vec<String>,
}

impl ListedService {
    /// Every service, in the file's order. A test holds the file to this
    /// shape, so an empty list means a build that ran no tests.
    #[must_use]
    pub fn every() -> Vec<Self> {
        serde_json::from_str(include_str!("../data/services.json")).unwrap_or_default()
    }

    /// The service that runs `image`, whatever its tag.
    #[must_use]
    pub fn of(image: &str) -> Option<Self> {
        let image = image.strip_prefix("docker.io/").unwrap_or(image);
        let image = image.split('@').next().unwrap_or(image);
        let name = image.rfind('/').map_or(0, |slash| slash + 1);
        let end = image[name..]
            .find(':')
            .map_or(image.len(), |tag| name + tag);
        Self::every()
            .into_iter()
            .find(|service| service.image == image[..end])
    }

    /// Every service as a row of the catalogue.
    #[must_use]
    pub fn items() -> Vec<StoreItem> {
        Self::every().iter().map(Self::item).collect()
    }

    /// Images of Docker Hub keep the ids that boxes recorded while the list
    /// came from there.
    fn item(&self) -> StoreItem {
        let mut parts = self.image.rsplit('/');
        let (_, owner) = (parts.next(), parts.next());
        let hub = self.image.split('/').count() < 3;
        let prefix = if hub { "service:dockerhub" } else { "service" };
        StoreItem::build()
            .id(StoreItem::id_for(prefix, &self.image))
            .kind(StoreKind::Service)
            .name(self.name.clone())
            .summary(self.summary.clone())
            .source(self.source.clone())
            .publisher(owner.unwrap_or("Docker Official Images").into())
            .author(self.author.rsplit('/').next().map(Into::into))
            .author_url(Some(self.author.clone()))
            .verified(owner.is_none().then_some(true))
            .category(Some(self.category.clone()))
            .install_ref(format!(
                "{}:{}",
                self.image,
                self.tag.as_deref().unwrap_or("latest")
            ))
            .icon_url(None)
            .done()
    }
}
