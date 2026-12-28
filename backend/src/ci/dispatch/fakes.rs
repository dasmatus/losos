//! In-memory stand-ins for the edge and the forge, for the dispatch tests.

use crate::ci::net::{Claimed, EdgeJob, EdgeSpec, Forge, Mesh, RepoInfo, Report};
use losos_states::State;
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex};

/// id, spec, state, outputs.
pub(super) type EdgeRow = (String, EdgeSpec, State, Option<Map<String, Value>>);

/// An edge that keeps jobs in memory, and lets the test play the box
/// that runs them.
#[derive(Default, losos_fields::Fields)]
#[fields(with(up))]
pub(super) struct FakeMesh {
    up: bool,
    jobs: Mutex<Vec<EdgeRow>>,
    /// Edge job id, artifact name, bytes.
    artifacts: Mutex<Vec<(String, String, Vec<u8>)>>,
}

impl Mesh for Arc<FakeMesh> {
    fn reachable(&self) -> bool {
        self.up
    }
    fn submit(&self, spec: &EdgeSpec, _archive: &[u8]) -> anyhow::Result<String> {
        let mut jobs = self.jobs.lock().unwrap();
        let id = format!("e{}", jobs.len() + 1);
        jobs.push((id.clone(), spec.clone(), State::Queued, None));
        Ok(id)
    }
    fn jobs(&self, wanted: &[(String, i64)]) -> anyhow::Result<Vec<EdgeJob>> {
        let jobs = self.jobs.lock().unwrap();
        Ok(wanted
            .iter()
            .filter_map(|(id, _)| jobs.iter().find(|j| &j.0 == id))
            .map(|(id, _, state, outputs)| {
                EdgeJob::build()
                    .id(id.clone())
                    .state(*state)
                    .runner(Some("box-2".into()))
                    .exit_code(Some(i64::from(*state == State::Failure)))
                    .outputs(outputs.clone())
                    .log(format!("[{state}]\n"))
                    .log_len(1)
                    .done()
            })
            .collect())
    }
    fn cancel(&self, id: &str) -> anyhow::Result<()> {
        for j in self.jobs.lock().unwrap().iter_mut() {
            if j.0 == id {
                j.2 = State::Cancelled;
            }
        }
        Ok(())
    }
    fn claim(&self, _foreign: bool, _wait: u32) -> anyhow::Result<Option<Claimed>> {
        Ok(None)
    }
    fn update(&self, _id: &str, _report: &Report) -> anyhow::Result<bool> {
        Ok(false)
    }
    fn put_artifact(&self, id: &str, name: &str, data: &[u8]) -> anyhow::Result<()> {
        let row = (id.to_string(), name.to_string(), data.to_vec());
        self.artifacts.lock().unwrap().push(row);
        Ok(())
    }
    fn artifact_names(&self, id: &str) -> anyhow::Result<Vec<String>> {
        let all = self.artifacts.lock().unwrap();
        Ok(all
            .iter()
            .filter(|a| a.0 == id)
            .map(|a| a.1.clone())
            .collect())
    }
    fn take_artifact(&self, id: &str, name: &str) -> anyhow::Result<Vec<u8>> {
        let mut all = self.artifacts.lock().unwrap();
        let at = all.iter().position(|a| a.0 == id && a.1 == name);
        Ok(at.map_or_default(|i| all.remove(i).2))
    }
}

impl FakeMesh {
    pub(super) fn finish(
        &self,
        name_part: &str,
        state: State,
        outputs: Option<&Map<String, Value>>,
    ) {
        for j in self.jobs.lock().unwrap().iter_mut() {
            if j.1.name().contains(name_part) {
                j.2 = state;
                j.3 = outputs.cloned();
            }
        }
    }
    pub(super) fn names(&self) -> Vec<String> {
        self.jobs
            .lock()
            .unwrap()
            .iter()
            .map(|j| j.1.name().clone())
            .collect()
    }
}

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct FakeForge {
    archive: Vec<u8>,
}

impl Forge for Arc<FakeForge> {
    fn info(&self, _o: &str, _r: &str, _u: &str, git_ref: &str) -> anyhow::Result<RepoInfo> {
        Ok(RepoInfo::build()
            .private(false)
            .default_branch("main".into())
            .permission("admin".into())
            .r#ref(if git_ref.is_empty() {
                "refs/heads/main".into()
            } else {
                git_ref.into()
            })
            .sha(Some("c".repeat(40)))
            .done())
    }
    fn archive(&self, _o: &str, _r: &str, _s: &str) -> anyhow::Result<Vec<u8>> {
        Ok(self.archive.clone())
    }
}

pub(super) fn archive(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::fast(),
    ));
    for (path, text) in files {
        let mut h = tar::Header::new_gnu();
        h.set_size(text.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append_data(&mut h, path, text.as_bytes()).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}
