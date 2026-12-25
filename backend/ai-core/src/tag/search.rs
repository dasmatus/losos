//! The unified search: what every source found, cut to what the reader may
//! read themselves and graded by the areas.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use losos_visibility::Visibility;
use serde::{Deserialize, Serialize};

use super::{Area, Reader, State};

/// One hit of the unified search, whatever source it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(path, snippet))]
pub struct SearchHit {
    /// What to name the hit in an answer: a cloud file's path, a repo's
    /// `owner/repo:file`, a mailbox's, a room's.
    path: String,
    /// Text around the match, alternating plain/marked runs.
    snippet: Vec<String>,
    /// Which source: `cloud`, `git`, `mail` or `chat`.
    source: String,
    /// The area that graded it, when one does.
    #[serde(skip)]
    area: Option<Area>,
}

/// A line of a repository that matched.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct RepoHit {
    owner: String,
    repo: String,
    path: String,
    snippet: Vec<String>,
}

/// What each source found, as `(path, snippet)` where no more is needed.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Found {
    files: Vec<(String, Vec<String>)>,
    repos: Vec<RepoHit>,
    mail: Vec<(String, Vec<String>)>,
    /// By room id.
    rooms: Vec<(String, Vec<String>)>,
}

impl State {
    /// The hits `reader` may read at `clearance`, at most `most`, files
    /// first, then repositories, mail and rooms.
    #[must_use]
    pub fn search(
        &self,
        reader: &Reader,
        clearance: Visibility,
        found: Found,
        most: usize,
    ) -> Vec<SearchHit> {
        let files = found.files.into_iter().filter(|_| reader.reads_cloud());
        let repos = found.repos.into_iter();
        let rooms = found.rooms.into_iter();
        files
            .map(|hit| self.graded("cloud", hit))
            .chain(
                repos
                    .filter(|hit| reader.reads_repo(&hit.owner))
                    .map(|hit| self.graded_repo(hit)),
            )
            .chain(found.mail.into_iter().map(|hit| self.graded("mail", hit)))
            .chain(
                rooms
                    .filter(|(room, _)| reader.reads_room(room))
                    .map(|hit| self.graded("chat", hit)),
            )
            .filter(|hit| {
                let area = hit.area.as_ref();
                reader.reads_area(area) && State::allowed(clearance, area)
            })
            .take(most)
            .collect()
    }

    fn graded(&self, source: &str, (path, snippet): (String, Vec<String>)) -> SearchHit {
        SearchHit {
            area: self.area_of(source, &path).cloned(),
            path,
            snippet,
            source: source.into(),
        }
    }

    /// The repository's own `owner/repo` grades it; the hit's file lands
    /// inside.
    fn graded_repo(&self, hit: RepoHit) -> SearchHit {
        let repo = format!("{}/{}", hit.owner, hit.repo);
        SearchHit {
            area: self.area_of("git", &repo).cloned(),
            path: format!("{repo}:{}", hit.path),
            snippet: hit.snippet,
            source: "git".into(),
        }
    }
}

#[cfg(test)]
mod tests;
