//! The public registries whose images may be looked up. An image from
//! anywhere else counts as private, whatever that registry answers.

/// A registry anyone may read without an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registry {
    DockerHub,
    GitHub,
    Quay,
    GitLab,
    Microsoft,
    Amazon,
    Google,
    Kubernetes,
    LinuxServer,
    Codeberg,
}

impl Registry {
    fn all() -> [Self; 10] {
        [
            Self::DockerHub,
            Self::GitHub,
            Self::Quay,
            Self::GitLab,
            Self::Microsoft,
            Self::Amazon,
            Self::Google,
            Self::Kubernetes,
            Self::LinuxServer,
            Self::Codeberg,
        ]
    }

    /// The registry an image names, `None` for one not on the list. A port
    /// or a different spelling is a different host.
    #[must_use]
    pub fn named(host: &str) -> Option<Self> {
        if matches!(host, "index.docker.io" | "registry-1.docker.io") {
            return Some(Self::DockerHub);
        }
        Self::all().into_iter().find(|one| one.host() == host)
    }

    /// The name an image carries.
    #[must_use]
    pub fn host(self) -> &'static str {
        match self {
            Self::DockerHub => "docker.io",
            Self::GitHub => "ghcr.io",
            Self::Quay => "quay.io",
            Self::GitLab => "registry.gitlab.com",
            Self::Microsoft => "mcr.microsoft.com",
            Self::Amazon => "public.ecr.aws",
            Self::Google => "gcr.io",
            Self::Kubernetes => "registry.k8s.io",
            Self::LinuxServer => "lscr.io",
            Self::Codeberg => "codeberg.org",
        }
    }

    /// The host that answers for its images.
    #[must_use]
    pub fn api(self) -> &'static str {
        match self {
            Self::DockerHub => "registry-1.docker.io",
            other => other.host(),
        }
    }

    /// The only host that may hand out a token for it.
    #[must_use]
    pub fn token_host(self) -> &'static str {
        match self {
            Self::DockerHub => "auth.docker.io",
            Self::GitLab => "gitlab.com",
            Self::LinuxServer => "ghcr.io",
            other => other.host(),
        }
    }
}
