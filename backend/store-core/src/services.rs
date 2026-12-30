//! The Docker Hub searches the Store's services come from, and what is taken
//! out of each answer.

use alloc::{format, string::String, vec::Vec};
use serde::Deserialize;

use crate::{StoreItem, StoreKind, Text};

/// One Docker Hub search the services catalogue is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ServiceQuery {
    Postgres,
    Redis,
    Mariadb,
    Nginx,
    Jellyfin,
    Navidrome,
    Minio,
    Syncthing,
    Grafana,
    Prometheus,
    HomeAssistant,
    NodeRed,
}

impl ServiceQuery {
    /// Every search, in the order their results are listed.
    #[must_use]
    pub fn every() -> [Self; 12] {
        [
            Self::Postgres,
            Self::Redis,
            Self::Mariadb,
            Self::Nginx,
            Self::Jellyfin,
            Self::Navidrome,
            Self::Minio,
            Self::Syncthing,
            Self::Grafana,
            Self::Prometheus,
            Self::HomeAssistant,
            Self::NodeRed,
        ]
    }

    /// The word Docker Hub is asked for, which is the image's own name.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Postgres => "postgres",
            Self::Redis => "redis",
            Self::Mariadb => "mariadb",
            Self::Nginx => "nginx",
            Self::Jellyfin => "jellyfin",
            Self::Navidrome => "navidrome",
            Self::Minio => "minio",
            Self::Syncthing => "syncthing",
            Self::Grafana => "grafana",
            Self::Prometheus => "prometheus",
            Self::HomeAssistant => "home-assistant",
            Self::NodeRed => "node-red",
        }
    }

    /// The category its results belong to; Docker Hub's search names none.
    /// The Store's Automation, Files and Media pages go by these.
    #[must_use]
    pub fn category(self) -> &'static str {
        match self {
            Self::Postgres | Self::Redis | Self::Mariadb => "databases",
            Self::Nginx => "web",
            Self::Jellyfin | Self::Navidrome => "media",
            Self::Minio | Self::Syncthing => "files",
            Self::Grafana | Self::Prometheus => "monitoring",
            Self::HomeAssistant | Self::NodeRed => "automation",
        }
    }

    /// What the Store calls it.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Self::Postgres => "PostgreSQL",
            Self::Redis => "Redis",
            Self::Mariadb => "MariaDB",
            Self::Nginx => "Nginx",
            Self::Jellyfin => "Jellyfin",
            Self::Navidrome => "Navidrome",
            Self::Minio => "MinIO",
            Self::Syncthing => "Syncthing",
            Self::Grafana => "Grafana",
            Self::Prometheus => "Prometheus",
            Self::HomeAssistant => "Home Assistant",
            Self::NodeRed => "Node-RED",
        }
    }

    /// The address of its search. Docker Hub does not put the image people
    /// mean first, so the answer has to be long enough to hold it.
    #[must_use]
    pub fn url(self) -> String {
        format!(
            "https://hub.docker.com/v2/search/repositories/?query={}&page_size=25",
            self.words()
        )
    }

    /// The one row a search is worth: the most used image that is the thing
    /// itself. The rest of the answer is charts, exporters and copies.
    #[must_use]
    pub fn best(self, body: &str) -> Option<StoreItem> {
        let answer: Answer = serde_json::from_str(body).ok()?;
        answer
            .results
            .into_iter()
            .filter(|result| result.is(self.words()))
            .max_by_key(|result| result.pull_count)
            .map(|result| result.item(self))
    }
}

#[derive(Debug, Deserialize)]
struct Answer {
    results: Vec<Found>,
}

/// One image Docker Hub found.
#[derive(Debug, Deserialize)]
struct Found {
    #[serde(default)]
    repo_name: String,
    #[serde(default)]
    short_description: Option<String>,
    #[serde(default)]
    is_official: bool,
    #[serde(default)]
    pull_count: u64,
}

impl Found {
    /// The publisher, and the image's own name after it.
    fn parts(&self) -> (&str, &str) {
        self.repo_name
            .split_once('/')
            .unwrap_or(("", &self.repo_name))
    }

    /// Whether this is an image called `words`, under a name that is safe in
    /// an id and an image reference.
    fn is(&self, words: &str) -> bool {
        let (publisher, image) = self.parts();
        let safe = |part: &str| {
            part.chars().all(|letter| {
                letter.is_ascii_lowercase()
                    || letter.is_ascii_digit()
                    || matches!(letter, '-' | '_')
            })
        };
        image == words
            && self.repo_name.len() <= 140
            && safe(publisher)
            && !self.repo_name.starts_with('/')
            && !publisher.ends_with("charts")
            // LinuxServer's images start as root and change user, which
            // nothing on this box may.
            && !matches!(publisher, "mcp" | "linuxserver")
    }

    fn item(&self, query: ServiceQuery) -> StoreItem {
        let name = &self.repo_name;
        StoreItem::build()
            .id(StoreItem::id_for("service:dockerhub", name))
            .kind(StoreKind::Service)
            .name(query.title().into())
            .summary(
                Text::clean(self.short_description.as_deref().unwrap_or(""), 600)
                    .unwrap_or_else(|| format!("Published as {name} on Docker Hub.")),
            )
            .source("Docker Hub".into())
            .publisher(if self.is_official {
                "Docker Official Images".into()
            } else {
                self.parts().0.into()
            })
            .verified(self.is_official.then_some(true))
            .category(Some(query.category().into()))
            .install_ref(format!("{name}:latest"))
            .icon_url(None)
            .done()
    }
}
