//! What a file names itself: its jobs, volumes, steps and matrix.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use crate::{
    entry::{Entry, Path, Step},
    reader::Reader,
};

/// Every key and value of a file.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Names {
    entries: Vec<Entry>,
}

impl Names {
    pub(crate) fn read(text: &str) -> Names {
        Names {
            entries: Reader::read(text),
        }
    }

    /// The entry a byte is in or beside.
    pub(crate) fn holding(&self, at: usize) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.holds(at))
    }

    /// The keys right under a place.
    pub(crate) fn keys(&self, place: &[Step]) -> Vec<String> {
        let keys = self.entries.iter().filter(|entry| entry.is_key());
        let names = keys.filter(|entry| entry.place() == place);
        names
            .filter_map(|entry| match entry.path().last() {
                Some(Step::Key(name)) => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    /// The word that is the value of a key at a place.
    pub(crate) fn word(&self, place: &[Step], key: &str) -> Option<String> {
        let mut path = place.to_vec();
        path.push(Step::key(key));
        let mut values = self.entries.iter().filter(|entry| !entry.is_key());
        let value = values.find(|entry| *entry.path() == path)?;
        Some(value.text().clone())
    }

    /// What a step uses, without its version.
    pub(crate) fn action(&self, step: &[Step]) -> Option<String> {
        let uses = self.word(step, "uses")?;
        Some(uses.split('@').next().unwrap_or_default().to_string())
    }

    /// The names under a key at the top of the file, such as its jobs.
    pub(crate) fn top(&self, key: &str) -> Vec<String> {
        self.keys(&[Step::key(key)])
    }

    /// The job a place is in, as a place.
    pub(crate) fn job(path: &[Step]) -> Option<&[Step]> {
        let jobs = path.first() == Some(&Step::key("jobs"));
        path.get(..2).filter(|_| jobs)
    }

    /// The places of a job's steps that have an `id`, with it.
    pub(crate) fn steps(&self, job: &[Step]) -> Vec<(Path, String)> {
        let mut list = job.to_vec();
        list.push(Step::key("steps"));
        let ids = self.entries.iter().filter(|entry| {
            let path = entry.path();
            let id = path.len() == list.len() + 2 && path.last() == Some(&Step::key("id"));
            id && !entry.is_key() && path.starts_with(&list)
        });
        ids.map(|entry| {
            let step = entry.path()[..=list.len()].to_vec();
            (step, entry.text().clone())
        })
        .collect()
    }

    /// The names a job's matrix gives a value.
    pub(crate) fn matrix(&self, job: &[Step]) -> Vec<String> {
        let mut matrix = job.to_vec();
        matrix.extend(["strategy", "matrix"].map(Step::key));
        let mut names = self.keys(&matrix);
        names.retain(|name| !matches!(name.as_str(), "include" | "exclude"));
        matrix.push(Step::key("include"));
        let more = self.entries.iter().filter(|entry| {
            entry.is_key()
                && entry.path().len() == matrix.len() + 2
                && entry.path().starts_with(&matrix)
        });
        for entry in more {
            if !names.contains(entry.text()) {
                names.push(entry.text().clone());
            }
        }
        names
    }

    /// The variables set for a place: the file's, the job's and the step's.
    pub(crate) fn variables(&self, path: &[Step]) -> Vec<String> {
        let mut names = Vec::new();
        for depth in 0..=path.len() {
            let mut place = path[..depth].to_vec();
            place.push(Step::key("env"));
            for name in self.keys(&place) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }
}
