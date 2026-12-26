//! Who made a call, and what that lets them do.

/// Who made a call.
pub(crate) enum Principal {
    /// The admin token: the claim's reply, the printed spare key, or this
    /// daemon replaying a terminal call made with a spare-key token.
    Spare,
    /// Someone LosOS Login signed in, or a terminal call made with their token.
    Person(crate::people::Person),
    /// The company edge the owner let manage this box, through the box's
    /// own tunnel (`crate::edge::Manager::active`). It may use the sections
    /// `sections.json` lists under `edge`, and nothing admin.
    Edge,
    /// The LosOS companion in someone's AI tools, as the person who signed
    /// it in: the routes `backend/agents.json` lists as tools, within what
    /// the person may do and let their AI tools do (`agents::Grants`).
    Companion(crate::people::Person),
    /// A computer's backups, as the person LosOS Login signed them in as
    /// (`losos_access::BACKUPS_CLIENT_ID`): `POST /api/devices/backups`
    /// only, which makes that person's own credentials and nobody else's.
    Backups(crate::people::Person),
    /// A LosOS Desktop computer joined to this box, reading the people list
    /// (`crate::directory`): `GET /api/directory/people` only. Nobody.
    Directory(crate::directory::Computer),
}

impl Principal {
    pub(in crate::http) fn audit_name(&self) -> &str {
        match self {
            Principal::Spare => "spare-key",
            Principal::Person(p) | Principal::Companion(p) | Principal::Backups(p) => p.name(),
            Principal::Edge => "edge",
            Principal::Directory(c) => c.device(),
        }
    }

    pub(in crate::http) fn is_admin(&self) -> bool {
        match self {
            Principal::Spare => true,
            // The companion's person is shaped by their grants already.
            Principal::Person(p) | Principal::Companion(p) => p.is_admin(),
            Principal::Edge | Principal::Backups(_) | Principal::Directory(_) => false,
        }
    }

    pub(in crate::http) fn person(&self) -> Option<&crate::people::Person> {
        match self {
            Principal::Spare | Principal::Edge | Principal::Directory(_) => None,
            Principal::Person(p) | Principal::Companion(p) | Principal::Backups(p) => Some(p),
        }
    }
}

impl Principal {
    /// The LosOS Cloud account a template lands in: the owner's files are
    /// `notshared`'s, everyone else's carry their own name.
    pub(in crate::http) fn cloud_user(&self) -> String {
        match self.person() {
            Some(p) if !p.groups().iter().any(|g| g == crate::people::OWNER) => p.name().clone(),
            _ => crate::setup::DEFAULT_ADMIN_USER.to_string(),
        }
    }
}
