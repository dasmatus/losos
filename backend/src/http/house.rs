//! What the admission rules look up on this box: its secrets, the people
//! file, LosOS Login's word on a token, the grants and the mutes.

use crate::http::Api;
use losos_admission_core::identity::Known;
use losos_admission_core::reach::House;
use losos_admission_core::secret::Secret;
use losos_chat_core::companion::Client;
use losos_people_core::directory::Computer;
use losos_people_core::person::Person;
use losos_people_core::sections::SectionTable;

/// This box, to [`losos_admission_core`].
pub(super) struct Here<'a> {
    api: &'a Api,
}

impl<'a> Here<'a> {
    pub(super) fn new(api: &'a Api) -> Self {
        Self { api }
    }

    /// Whether `presented` is this box's proxy token (`$LOSOS_PROXY_TOKEN_FILE`),
    /// the secret the box enrolled with its edge by: only the box and that edge
    /// hold it. Read per call, like the market relay does.
    fn is_edge_token(presented: &str) -> bool {
        std::env::var("LOSOS_PROXY_TOKEN_FILE")
            .ok()
            .filter(|file| !file.is_empty())
            .and_then(|file| std::fs::read_to_string(file).ok())
            .is_some_and(|kept| Secret::is_kept(presented, &kept))
    }
}

impl Known for Here<'_> {
    fn is_admin_token(&self, presented: &str) -> bool {
        Secret::same(presented, &self.api.token)
    }

    fn is_managing_edge(&self, presented: Option<&str>) -> bool {
        presented.is_some_and(Self::is_edge_token) && self.api.backend.edge_manager_active()
    }

    fn signs_in(&self) -> bool {
        self.api.people.headers()
    }

    fn person(&self, name: &str) -> Option<Person> {
        self.api.people.get(name).unwrap_or_else(|error| {
            tracing::error!(?error, "the people file could not be read");
            None
        })
    }

    fn computer(&self, token: &str) -> Option<Computer> {
        self.api.directory.check(token, losos_access::now_secs())
    }

    fn login(&self, token: &str, host: &str) -> Option<(String, Client)> {
        let grant = self.api.companion.check(token, host)?;
        Some((grant.person().clone(), grant.client()))
    }

    fn as_agent(&self, person: Person) -> Person {
        crate::agents::GrantFile::agent(person)
    }
}

impl House for Here<'_> {
    fn sections(&self) -> &SectionTable {
        crate::sections::table()
    }

    fn agent_refusal(
        &self,
        person: &str,
        method: &str,
        pattern: &str,
        confirm: Option<&str>,
    ) -> Option<String> {
        crate::agents::GrantFile::from_env()
            .of(person)
            .check(
                crate::agents::Catalogue::bare().for_route(method, pattern),
                confirm,
            )
            .err()
            .map(|refusal| refusal.sentence())
    }

    fn gateway(&self) -> Option<String> {
        self.api.backend.managed_by()
    }

    fn muted(&self, person: &str) -> Option<serde_json::Value> {
        let hold = self.api.moderation.muted(person, crate::login::now())?;
        Some(serde_json::json!(hold))
    }
}
