//! What an assistant reads before it answers.

use crate::http::search::text::TextSearch;
use crate::http::Api;
use std::path::Path;

/// What an assistant reads before it answers.
pub(in crate::http) struct TagMaterial;

impl TagMaterial {
    /// One ask's search, the unified one, at the ask's own clearance: the
    /// cloud text and git as the routes relay them, the rooms out of the
    /// listener's cache. The mail joins through its own JMAP where a route
    /// has the person's sessions (`get_search`).
    pub(in crate::http) fn tag_material(
        api: &Api,
        reader: &crate::tag::Reader,
        clearance: crate::tag::Visibility,
        question: &str,
    ) -> Result<serde_json::Value, String> {
        let terms = crate::textsearch::Marks::terms(question);
        if terms.is_empty() {
            return Err("an ask needs something to look for".into());
        }
        let cloud = Self::text_hits::<crate::textsearch::CloudHit>(
            "LOSOS_SEARCH_CLOUD_SOCKET",
            &terms,
            "q",
        );
        let git =
            Self::text_hits::<crate::textsearch::GitHit>("LOSOS_SEARCH_GIT_SOCKET", &terms, "q");
        let chat = api.tag.events().find(&terms, 8);
        Ok(serde_json::to_value(
            api.tag
                .search(reader, clearance, &cloud, &git, Vec::new(), chat),
        )
        .unwrap_or_else(|_| serde_json::json!([])))
    }

    /// Ask one of the search sockets, as [`text_search`] does for a route,
    /// and take its hits alone.
    pub(in crate::http) fn text_hits<T: serde::de::DeserializeOwned>(
        socket_var: &str,
        question: &[String],
        param: &str,
    ) -> Vec<T> {
        let Some(socket) = std::env::var_os(socket_var) else {
            return Vec::new();
        };
        let _ = param;
        match crate::textsearch::ask::<T>(
            Path::new(&socket),
            &question.join(" "),
            8,
            TextSearch::text_search_timeout(),
        ) {
            Ok(answer) => answer.into_hits(),
            Err(e) => {
                tracing::warn!(error = ?e, socket = %socket_var, "a tag search's source was quiet");
                Vec::new()
            }
        }
    }
}
