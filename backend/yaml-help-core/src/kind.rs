//! Which of the box's files a YAML text is.

/// What reads the file, which decides what may stand in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Mesh CI: a file of `.github/workflows/`.
    Workflow,
    /// An app: a Compose file.
    Compose,
    /// A machine's first start.
    CloudInit,
    /// Any other YAML.
    Plain,
}

impl Kind {
    /// The kinds that have keys of their own.
    pub(crate) fn known() -> [Kind; 3] {
        [Kind::Workflow, Kind::Compose, Kind::CloudInit]
    }

    /// By the path or name of a file, or else by what stands in it.
    #[must_use]
    pub fn of(path: &str, text: &str) -> Kind {
        let mut parts = path.rsplit('/');
        let name = parts.next().unwrap_or_default().to_ascii_lowercase();
        let folder = (parts.next(), parts.next());
        let stem = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(stem, _)| stem);
        if folder == (Some("workflows"), Some(".github")) {
            return Kind::Workflow;
        }
        let compose = ["compose", "docker-compose"].into_iter();
        let mut compose = compose.map(|start| stem.strip_prefix(start));
        if compose.any(|rest| rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))) {
            return Kind::Compose;
        }
        if matches!(stem, "user-data" | "cloud-init" | "cloud-config") {
            return Kind::CloudInit;
        }
        Kind::sniff(text)
    }

    fn sniff(text: &str) -> Kind {
        if text.starts_with("#cloud-config") {
            return Kind::CloudInit;
        }
        let has = |key: &str| {
            let mut lines = text.lines();
            lines.any(|line| {
                line.strip_prefix(key)
                    .is_some_and(|rest| rest.starts_with(':'))
            })
        };
        match (has("jobs"), has("on"), has("services")) {
            (true, true, _) => Kind::Workflow,
            (_, _, true) => Kind::Compose,
            _ => Kind::Plain,
        }
    }

    /// Its name in the keys of the web catalogue.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::Workflow => "workflow",
            Kind::Compose => "compose",
            Kind::CloudInit => "cloudInit",
            Kind::Plain => "plain",
        }
    }

    /// What may stand in it, as `api/*.json` writes it.
    pub(crate) fn api(self) -> &'static str {
        match self {
            Kind::Workflow => include_str!("../api/workflow.json"),
            Kind::Compose => include_str!("../api/compose.json"),
            Kind::CloudInit => include_str!("../api/cloud-init.json"),
            Kind::Plain => "{}",
        }
    }
}
