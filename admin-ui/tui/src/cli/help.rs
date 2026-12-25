//! The catalogue keys of the CLI's one-line help, its options and arguments.

/// The catalogue keys of the CLI's one-line help, its options and arguments.
pub(super) struct Help;

impl Help {
    /// Every subcommand's path and the catalogue key of its one-line help.
    pub(super) fn about() -> &'static [(&'static [&'static str], &'static str)] {
        &[
            (&["open"], "tui.help.cmd.open"),
            (&["login"], "tui.help.cmd.login"),
            (&["logout"], "tui.help.cmd.logout"),
            (&["auth"], "tui.help.cmd.auth"),
            (&["auth", "login"], "tui.help.cmd.login"),
            (&["auth", "logout"], "tui.help.cmd.logout"),
            (&["auth", "status"], "tui.help.cmd.authStatus"),
            (&["auth", "token"], "tui.help.cmd.authToken"),
            (&["hosts"], "tui.help.cmd.hosts"),
            (&["key"], "tui.help.cmd.key"),
            (&["key", "import"], "tui.help.cmd.keyImport"),
            (&["key", "list"], "tui.help.cmd.keyList"),
            (&["key", "remove"], "tui.help.cmd.keyRemove"),
            (&["call"], "tui.help.cmd.call"),
            (&["graph"], "tui.graph.help"),
            (&["edge"], "tui.help.cmd.edge"),
            (&["edge", "secret"], "tui.help.cmd.secret"),
            (&["edge", "secret", "list"], "tui.help.cmd.secretList"),
            (&["edge", "secret", "set"], "tui.help.cmd.secretSet"),
            (&["edge", "reconcile"], "tui.help.cmd.reconcile"),
            (&["edge", "escrow"], "tui.help.cmd.escrow"),
            (&["edge", "escrow", "releaser"], "tui.help.cmd.releaser"),
            (&["ci"], "tui.help.cmd.ci"),
            (&["ci", "setup"], "tui.help.cmd.ciSetup"),
            (&["cloud"], "tui.help.cmd.cloud"),
            (&["cloud", "setup"], "tui.help.cmd.cloudSetup"),
            (&["sync"], "tui.sync.help"),
            (&["sync", "status"], "tui.sync.helpStatus"),
            (&["sync", "background"], "tui.sync.helpBackground"),
            (&["repos"], "tui.help.cmd.git"),
            (&["repos", "setup"], "tui.help.cmd.gitSetup"),
            (&["agents"], "tui.help.cmd.agents"),
            (&["agents", "list"], "tui.help.cmd.agentsList"),
            (&["agents", "install"], "tui.help.cmd.agentsInstall"),
            (&["agents", "remove"], "tui.help.cmd.agentsRemove"),
            (&["mcp"], "tui.help.cmd.mcp"),
            #[cfg(not(target_arch = "wasm32"))]
            (&["lsp"], "tui.lsp.help"),
            (&["credentials"], "tui.help.cmd.credentials"),
            (&["credentials", "list"], "tui.help.cmd.credentialsList"),
            (&["credentials", "rotate"], "tui.help.cmd.credentialsRotate"),
            (&["options"], "tui.options.help"),
            (&["options", "list"], "tui.options.helpList"),
            (&["options", "get"], "tui.options.helpGet"),
            (&["options", "set"], "tui.options.helpSet"),
            (&["options", "unset"], "tui.options.helpUnset"),
            (&["bfs"], "tui.bfs.help"),
            (&["self-update"], "tui.help.cmd.selfUpdate"),
        ]
    }

    /// Every argument's id and the catalogue key of its help.
    fn args() -> &'static [(&'static str, &'static str)] {
        &[
            ("host", "tui.help.opt.host"),
            ("lang", "tui.help.opt.lang"),
            ("theme", "tui.help.opt.theme"),
            ("events", "tui.help.opt.json"),
            ("verbose", "tui.help.opt.verbose"),
            ("help", "tui.help.opt.help"),
            ("version", "tui.help.opt.version"),
            ("url", "tui.help.arg.url"),
            ("key", "tui.help.opt.key"),
            ("fingerprint", "tui.help.opt.fingerprint"),
            ("file", "tui.help.arg.file"),
            ("gpg", "tui.help.cmd.keyImportGpg"),
            ("method", "tui.help.arg.method"),
            ("path", "tui.help.arg.path"),
            ("json", "tui.help.arg.json"),
            ("document", "tui.graph.argDocument"),
            ("variables", "tui.graph.argVariables"),
            ("name", "tui.help.arg.name"),
            ("make", "tui.help.opt.newReleaser"),
            ("replace", "tui.help.opt.replaceReleaser"),
            ("edge", "tui.help.arg.edge"),
            ("repo", "tui.help.opt.repo"),
            ("print", "tui.help.opt.print"),
            ("device", "tui.help.opt.device"),
            ("tools", "tui.help.arg.tools"),
            ("yes", "tui.help.opt.yes"),
            ("filter", "tui.options.argFilter"),
            ("value", "tui.options.argValue"),
            ("flake", "tui.bfs.argFlake"),
            ("out_link", "tui.bfs.argOutLink"),
            ("dry_run", "tui.bfs.argDryRun"),
            ("out_dir", "tui.bfs.argOutDir"),
            ("no_container", "tui.bfs.argNoContainer"),
            ("check", "tui.help.opt.check"),
            ("tag", "tui.help.opt.tag"),
            ("force", "tui.help.opt.force"),
            ("folder", "tui.sync.optFolder"),
            ("watch", "tui.sync.optWatch"),
            ("fresh", "tui.sync.optFresh"),
            ("switch", "tui.sync.argSwitch"),
        ]
    }

    /// An argument whose help differs in one command from the table above.
    fn args_at() -> &'static [(&'static [&'static str], &'static str, &'static str)] {
        &[
            (&["bfs"], "edge", "tui.bfs.argEdge"),
            (
                &["key", "remove"],
                "fingerprint",
                "tui.help.arg.keyFingerprint",
            ),
            (
                &["credentials", "rotate"],
                "name",
                "tui.help.arg.credentialName",
            ),
        ]
    }

    pub(super) fn arg_help(path: &[&str], id: &str) -> Option<&'static str> {
        Help::args_at()
            .iter()
            .find(|(p, a, _)| *p == path && *a == id)
            .map(|(_, _, key)| *key)
            .or_else(|| {
                Help::args()
                    .iter()
                    .find(|(a, _)| *a == id)
                    .map(|(_, key)| *key)
            })
    }
}
