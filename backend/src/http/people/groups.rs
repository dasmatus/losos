//! The sections and roles an administrator hands out.

use crate::http::Api;

/// The sections and roles an administrator hands out.
pub(in crate::http) struct Groups;

impl Groups {
    /// The groups the Users pane may hand out: administrator, viewer, guest,
    /// one per section of `backend/sections.json`, and one per custom role.
    fn grantable_groups(
        presets: &std::collections::BTreeMap<String, crate::roles::Preset>,
    ) -> Vec<String> {
        let mut all = vec![
            crate::people::ADMINS.to_string(),
            crate::people::VIEWERS.to_string(),
            crate::roles::GUESTS.to_string(),
        ];
        all.extend(
            crate::sections::names()
                .into_iter()
                .map(|s| format!("losos-{s}")),
        );
        all.extend(
            presets
                .keys()
                .map(|id| format!("{}{id}", crate::roles::CUSTOM)),
        );
        all
    }

    /// `groups` from a request body, each one a group the pane may hand out,
    /// as the role they name bundles them (`crate::roles::normalize`).
    pub(in crate::http) fn requested_groups(
        api: &Api,
        doc: &serde_json::Value,
    ) -> Result<Vec<String>, String> {
        let Some(list) = doc.get("groups").and_then(|g| g.as_array()) else {
            return Err("groups must be a list".into());
        };
        let presets = api.roles.all();
        let allowed = Self::grantable_groups(&presets);
        let mut out = Vec::new();
        for g in list {
            let Some(g) = g.as_str() else {
                return Err("groups must be a list of names".into());
            };
            if !allowed.iter().any(|a| a == g) {
                return Err(format!("{g} is not a group this box hands out"));
            }
            if !out.iter().any(|o| o == g) {
                out.push(g.to_string());
            }
        }
        crate::roles::normalize(&out, &presets)
    }

    /// The name of the custom role `groups` hold, if any.
    pub(in crate::http) fn role_name(api: &Api, groups: &[String]) -> Option<String> {
        let id = crate::roles::role_of(groups).custom().clone()?;
        api.roles.all().get(&id).map(|p| p.name().clone())
    }

    /// A role as the log says it: "moderator", or a custom role's name.
    pub(in crate::http) fn role_words(api: &Api, groups: &[String]) -> String {
        Self::role_name(api, groups)
            .unwrap_or_else(|| crate::roles::role_of(groups).role().as_str().to_string())
    }

    /// The custom roles as `GET /api/people` lists them.
    pub(in crate::http) fn presets_json(
        presets: &std::collections::BTreeMap<String, crate::roles::Preset>,
    ) -> Vec<serde_json::Value> {
        presets
        .iter()
        .map(|(id, p)| serde_json::json!({ "id": id, "name": p.name(), "sections": p.sections() }))
        .collect()
    }

    /// Put everyone who holds custom role `id` in `groups` in place of what
    /// they had.
    pub(in crate::http) fn regroup(api: &Api, id: &str, groups: &[String]) -> anyhow::Result<()> {
        let mark = format!("{}{id}", crate::roles::CUSTOM);
        for person in api.people.list()? {
            if person.groups().contains(&mark) {
                api.people.set_access(person.name(), groups, None)?;
            }
        }
        Ok(())
    }
}
