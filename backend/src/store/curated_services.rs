//! The checked-in Docker Hub services the store offers when Docker Hub does
//! not answer, so the Services pane always has rows to show. Each names an
//! image that exists under its `latest` tag.

use super::{id_for, StoreItem, StoreKind};

/// One checked-in service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum CuratedService {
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

    /// The image without its tag, which is also the catalogue's name.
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

    fn category(self) -> &'static str {
        match self {
            Self::Postgres | Self::Redis | Self::Mariadb => "databases",
            Self::Nginx => "web",
            Self::Jellyfin => "media",
        }
    }

    fn item(self) -> StoreItem {
        let image = self.image();
        StoreItem {
            id: id_for("service:dockerhub", image),
            kind: StoreKind::Service,
            name: image.rsplit('/').next().unwrap_or(image).into(),
            summary: self.summary().into(),
            source: "Docker Hub".into(),
            publisher: self.publisher().into(),
            verified: None,
            category: Some(self.category().into()),
            install_ref: format!("{image}:latest"),
            icon_url: None,
        }
    }

    /// Every curated service as a store entry.
    pub(super) fn items() -> Vec<StoreItem> {
        Self::every().into_iter().map(Self::item).collect()
    }
}
