//! Where a project may keep its Compose file. Only Docker Hub and GitHub
//! are asked, for a page anyone can open, about an image that is proven
//! public already.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Ask, Image, Registry};

/// The pages of one image's project.
pub(crate) struct Places<'a> {
    owner: &'a str,
    name: &'a str,
    registry: Registry,
}

impl<'a> Places<'a> {
    /// `None` for an official image: its README shows one service of many,
    /// and the box knows the databases among them itself.
    pub(crate) fn of(image: &'a Image) -> Option<Self> {
        let (owner, name) = image.repository().split_once('/')?;
        let official = image.registry() == Registry::DockerHub && owner == "library";
        (!official && !name.contains('/')).then_some(Self {
            owner,
            name,
            registry: image.registry(),
        })
    }

    pub(crate) fn owner(&self) -> &'a str {
        self.owner
    }

    pub(crate) fn name(&self) -> &'a str {
        self.name
    }

    /// Its description on Docker Hub, and the page a person opens for it.
    pub(crate) fn hub(&self) -> Option<(Ask, String)> {
        let path = format!("{}/{}", self.owner, self.name);
        (self.registry == Registry::DockerHub).then(|| {
            (
                Ask::open(format!("https://hub.docker.com/v2/repositories/{path}/")),
                format!("https://hub.docker.com/r/{path}"),
            )
        })
    }

    /// The repository its name gives away, when no README names one.
    pub(crate) fn repository(&self) -> Option<String> {
        match self.registry {
            Registry::GitHub => Some(format!("{}/{}", self.owner, self.name)),
            Registry::LinuxServer => Some(format!("{}/docker-{}", self.owner, self.name)),
            _ => None,
        }
    }

    /// The files of `repository` to look at, the likeliest first. The last
    /// one is its README.
    pub(crate) fn files(repository: &str) -> Vec<(Ask, String)> {
        [
            "docker-compose.yml",
            "docker-compose.yaml",
            "compose.yaml",
            "compose.yml",
            "docker/docker-compose.yml",
            "README.md",
        ]
        .into_iter()
        .map(|file| {
            let raw = format!("https://raw.githubusercontent.com/{repository}/HEAD/{file}");
            let page = format!("https://github.com/{repository}/blob/HEAD/{file}");
            (Ask::open(raw), page)
        })
        .collect()
    }
}
