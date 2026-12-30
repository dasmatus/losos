//! Fakes set up for a test: without an edge, with a gateway, a
//! configuration repository or a mesh mirror.

use super::FakeLosos;

impl FakeLosos {
    /// A fake whose scan found nothing: the box with no edge in reach.
    #[must_use]
    pub fn without_edge(mut self) -> Self {
        let mut status = crate::edge::EdgeStatus::found(Vec::new(), true, None);
        status.set_checked_at(Some(1));
        self.edge = status;
        self.set_quirk(super::Quirk::EdgeScanning, false);
        self
    }

    /// A browse is in flight and nothing has answered yet.
    #[must_use]
    pub fn searching_for_edge(mut self) -> Self {
        self.edge = crate::edge::EdgeStatus::unknown();
        self.set_quirk(super::Quirk::EdgeScanning, true);
        self
    }

    /// A local edge gateway in reach and nothing else: the edge a box on a
    /// company network finds, its link secondary.
    #[must_use]
    pub fn with_local_gateway(mut self) -> Self {
        for e in self.edge.edges_mut() {
            e.set_official(false);
            e.set_tier(crate::edge::Tier::Secondary);
        }
        self.edge = crate::edge::EdgeStatus::found(self.edge.edges().clone(), true, None);
        self
    }

    /// An edge in reach that proved no LosOS identity: a company's own.
    /// Sharing is allowed through it, trading is not.
    #[must_use]
    pub fn with_company_edge(mut self) -> Self {
        for e in self.edge.edges_mut() {
            e.set_official(false);
            e.set_tier(crate::edge::Tier::Secondary);
        }
        self.edge.set_official(false);
        self.state_mut().set_claimed(true);
        self
    }

    /// A readable 40-character sha for commit number `number`.
    pub(crate) fn sha(number: u32) -> String {
        format!("{number:040x}")
    }

    /// The configuration repository switched on, pointing at a LosOS Repos
    /// that answers "exists" for the owner and the repository.
    #[must_use]
    pub fn with_config_repo(mut self) -> Self {
        self.repo = Some(
            crate::config_repo::RepoConfig::build()
                .owner("notshared".to_string())
                .name("losos-config".to_string())
                .git_url("http://127.0.0.1:3000".to_string())
                .token_file("/var/lib/losos-repos/admin-token".to_string())
                .remote_url(None)
                .done(),
        );
        self.git_routes.insert(
            "adminAccountEnsure notshared".to_string(),
            (200, r#"{"id": 2, "login": "notshared"}"#.to_string()),
        );
        self.git_routes.insert(
            "adminRepoEnsure notshared/losos-config".to_string(),
            (200, r#"{"id": 1, "name": "losos-config"}"#.to_string()),
        );
        self
    }

    /// The signing key of the peer box `with_mesh` trusts.
    pub(crate) fn peer_key() -> crate::mesh_sign::MeshKey {
        crate::mesh_sign::MeshKey::from_hex(&"22".repeat(32)).expect("a 32-byte seed")
    }

    /// Put `copy` in the folder in place of its box's earlier one; its sha.
    pub fn mesh_put(&mut self, copy: crate::mesh_folder::MeshCopy) -> String {
        let sha = copy.sha();
        self.mesh_copies
            .retain(|c| *c.box_name() != *copy.box_name());
        self.mesh_copies.push(copy);
        sha
    }

    /// Put `text` in the folder as the trusted peer's copy, signed at `at`.
    pub fn mesh_signed(&mut self, text: &str, at: i64) -> String {
        self.mesh_put(
            crate::mesh_folder::MeshCopy::build()
                .box_name("peer".to_string())
                .text(text.to_string())
                .seal(Some(Self::peer_key().seal(text, "peer", at)))
                .done(),
        )
    }

    /// A box with the mesh's folder; it is empty until a test puts copies there.
    #[must_use]
    pub fn with_mesh(mut self) -> Self {
        self.mesh = Some(
            crate::autoprovision::Mesh::build()
                .control("/run/losos-hivemind/control.sock".to_string())
                .box_name("mattbox".to_string())
                .trusted(vec![Self::peer_key().public()])
                .done(),
        );
        self.mesh_key_hex = Some("11".repeat(32));
        self
    }
}
