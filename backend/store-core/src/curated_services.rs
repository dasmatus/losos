//! The checked-in Docker Hub services the store offers when Docker Hub does
//! not answer, so the Services pane always has rows to show. Each names an
//! image that exists under its `latest` tag.

use alloc::{format, vec::Vec};

use crate::{ServiceQuery, StoreItem, StoreKind};

/// One checked-in service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CuratedService {
    Postgres,
    Redis,
    Nginx,
    Mariadb,
    Jellyfin,
}

impl CuratedService {
    fn every() -> [Self; 5] {
        [
            Self::Postgres,
            Self::Redis,
            Self::Nginx,
            Self::Mariadb,
            Self::Jellyfin,
        ]
    }

    /// The search it stands in for, which also names it.
    fn query(self) -> ServiceQuery {
        match self {
            Self::Postgres => ServiceQuery::Postgres,
            Self::Redis => ServiceQuery::Redis,
            Self::Nginx => ServiceQuery::Nginx,
            Self::Mariadb => ServiceQuery::Mariadb,
            Self::Jellyfin => ServiceQuery::Jellyfin,
        }
    }

    /// The image without its tag.
    fn image(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::Redis => "redis",
            Self::Nginx => "nginx",
            Self::Mariadb => "mariadb",
            Self::Jellyfin => "jellyfin/jellyfin",
        }
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Postgres => "PostgreSQL, the object-relational database.",
            Self::Redis => "An in-memory store for caching and queues.",
            Self::Nginx => "A web server and reverse proxy.",
            Self::Mariadb => "The community-developed MySQL-compatible database.",
            Self::Jellyfin => "Stream your own movies and music.",
        }
    }

    fn publisher(self) -> &'static str {
        match self {
            Self::Jellyfin => "jellyfin",
            Self::Postgres | Self::Redis | Self::Nginx | Self::Mariadb => "Docker Official Images",
        }
    }

    fn item(self) -> StoreItem {
        let image = self.image();
        StoreItem::build()
            .id(StoreItem::id_for("service:dockerhub", image))
            .kind(StoreKind::Service)
            .name(self.query().title().into())
            .summary(self.summary().into())
            .source("Docker Hub".into())
            .publisher(self.publisher().into())
            .verified(None)
            .category(Some(self.query().category().into()))
            .install_ref(format!("{image}:latest"))
            .icon_url(None)
            .done()
    }

    /// Every curated service as a store entry.
    #[must_use]
    pub fn items() -> Vec<StoreItem> {
        Self::every().into_iter().map(Self::item).collect()
    }
}
