//! A fresh fake appliance: the default world every test starts from.

use super::{FakeCommit, FakeLosos, GrowEffect, Overrides, State};

impl FakeLosos {
    /// The apps' settings of a fresh fake: a hundred ports, nothing built in.
    pub(crate) fn first_apps() -> crate::apps::Config {
        crate::apps::Config::build()
            .ports((30000, 30099))
            .builtin(Vec::new())
            .reserved(vec![8082])
            .taken(Vec::new())
            .done()
    }

    /// The one official edge a fresh fake finds on its network.
    pub(crate) fn first_edge() -> crate::edge::EdgeStatus {
        let mut status = crate::edge::EdgeStatus::found(
            vec![crate::edge::Edge::build()
                .name("edge".to_string())
                .url("http://edge.local:8443".to_string())
                .source(crate::edge::Source::Lan)
                .official(true)
                .gateway(None)
                .tunnel(Some("edge.local:2333".to_string()))
                .on_network(true)
                .tier(crate::edge::Tier::Tertiary)
                .cluster(None)
                .member(None)
                .official_cluster(None)
                .latency_ms(None)
                .version(None)
                .done()],
            true,
            None,
        );
        status.set_checked_at(Some(1));
        status
    }

    /// A fresh appliance: default state, the committed overrides body, no log.
    pub fn new() -> Self {
        FakeLosos {
            state: State::default(),
            config: Overrides::shipped().lines().map(str::to_string).collect(),
            log: Vec::new(),
            job_counter: 0,
            spawned: false,
            disks: Vec::new(),
            disk_sigs: std::collections::HashMap::new(),
            system: crate::add_disk::System::default(),
            add_disk_ran: Vec::new(),
            // 512 extents of the lvm2 default 4 MiB = 2 GiB of headroom, on a
            // 20 GiB filesystem. Both are arbitrary; what matters is that they
            // are non-zero so the happy path is the default.
            vg_free_extents: 512,
            persist_bytes: 20 * 1024 * 1024 * 1024,
            persist_used_bytes: 8 * 1024 * 1024 * 1024,
            grow_ran: Vec::new(),
            grow_effect: GrowEffect::Grows,
            luks_key_file: None,
            // Empty, so the default fake is a fresh appliance that has never
            // minted a code — the state the first-run wizard actually meets.
            recovery: crate::recovery::MemoryStore::empty(),
            apps: Some(Self::first_apps()),
            sources: super::FakeSources::default(),
            app_records: Vec::new(),
            app_jobs: Vec::new(),
            app_jobs_active: Vec::new(),
            market_routes: std::collections::BTreeMap::new(),
            market_config: None,
            market_ops: Vec::new(),
            escrow_seed: Some([7u8; 32]),
            public_names: None,
            public_tls: crate::edge::PublicTls::default(),
            relay_passes: Vec::new(),
            edge: Self::first_edge(),
            quirks: Self::no_quirks(),
            preferred_url: None,
            edge_said: r#""taken":true,"manages":true"#,
            edge_asked: 0,
            user_apps: crate::user_apps::UserApps::default(),
            app_data: std::collections::BTreeMap::new(),
            app_commits: std::collections::BTreeMap::new(),
            app_heads: std::collections::BTreeMap::new(),
            app_remotes: std::collections::BTreeMap::new(),
            app_pushes: Vec::new(),
            cloud_answers: std::collections::VecDeque::new(),
            cloud_calls: Vec::new(),
            options_doc: None,
            repo: None,
            branch: "main".to_string(),
            commits: vec![FakeCommit::build()
                .sha(Self::sha(0))
                .subject("losos install".to_string())
                .body(String::new())
                .done()],
            remote_commits: Vec::new(),
            remote_overrides: None,
            remote_changes: Vec::new(),
            pushed: Vec::new(),
            fast_forwarded: Vec::new(),
            git_routes: std::collections::BTreeMap::new(),
            git_calls: Vec::new(),
            sync_report: None,
            upstream: None,
            upstream_head: None,
            upstream_bases: std::collections::HashMap::new(),
            upstream_mark: None,
            upstream_report: None,
            commit_seq: 1,
            mesh: None,
            mesh_copies: Vec::new(),
            mesh_key_hex: None,
            mesh_published: Vec::new(),
            mesh_mark: None,
            mesh_report: None,
            backup_target: None,
            units_started: Vec::new(),
            units_stopped: Vec::new(),
            unit_poll: crate::supervisor::Poll::Wait,
            backup_log: String::new(),
            backup_report: None,
            restore_code: None,
            restored_overrides: None,
            clock: 1_700_000_000,
            grace_secs: 900,
            rebooted: false,
            erase_report: None,
            store: crate::store::State::default(),
            store_responses: std::collections::BTreeMap::new(),
            store_fetches: Vec::new(),
            store_token_seq: 1,
            gate: losos_gate::Gate::decide(
                Some("LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TIER=tertiary\n"),
                false,
            ),
        }
    }
}
