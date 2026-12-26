//! GitHub Actions workflows: reading `.github/workflows/*.yml` out of a
//! commit's archive and its YAML. What a workflow means is
//! `losos_ci_core::workflow`, here by the names the service calls it.

use losos_ci_core::expr::Loose;
use serde_json::{json, Map, Value};

pub use losos_ci_core::workflow::{Event, Planned, RunInfo, Trigger, Workflow};

/// YAML to JSON, every key a string (`on: 3:` and the like).
pub fn yaml_to_json(yaml: &serde_yaml::Value) -> Value {
    use serde_yaml::Value as Y;
    match yaml {
        Y::Null => Value::Null,
        Y::Bool(b) => Value::Bool(*b),
        Y::Number(n) => {
            if let Some(i) = n.as_i64() {
                json!(i)
            } else if let Some(u) = n.as_u64() {
                json!(u)
            } else {
                n.as_f64()
                    .and_then(serde_json::Number::from_f64)
                    .map_or(Value::Null, Value::Number)
            }
        }
        Y::String(s) => Value::String(s.clone()),
        Y::Sequence(items) => Value::Array(items.iter().map(yaml_to_json).collect()),
        Y::Mapping(m) => Value::Object(
            m.iter()
                .map(|(k, v)| {
                    let key = match k {
                        Y::String(s) => s.clone(),
                        Y::Bool(b) => b.to_string(),
                        other => Loose::to_text(&yaml_to_json(other)),
                    };
                    (key, yaml_to_json(v))
                })
                .collect(),
        ),
        Y::Tagged(t) => yaml_to_json(&t.value),
    }
}

/// Read one workflow file.
pub(crate) fn parse(file: &str, text: &str) -> Result<Workflow, String> {
    let yaml: serde_yaml::Value =
        serde_yaml::from_str(text).map_err(|err| format!("{file}: {err}"))?;
    Workflow::from_document(file, yaml_to_json(&yaml))
}

/// `needs:` of one job.
pub(crate) fn needs_of(job: &Value) -> Vec<String> {
    Workflow::needs_of(job)
}

/// The `github` context of a run (the job's id is filled in per job).
pub(crate) fn github_context(run: &RunInfo<'_>) -> Value {
    run.github_context()
}

/// Plan job `id` now that its needs are done.
/// `Ok(None)`: its `if` says no (skipped).
pub(crate) fn plan_job(
    wf: &Workflow,
    id: &str,
    github: &Value,
    needs: &Map<String, Value>,
    needs_failed: bool,
    cancelled: bool,
) -> Result<Option<Vec<Planned>>, String> {
    wf.plan_job(id, github, needs, needs_failed, cancelled)
}

/// Every workflow file in a commit's archive (`.github/workflows/*.yml`
/// and `*.yaml`, not in subdirectories), with its text.
pub(crate) fn files_in_archive(archive: &[u8]) -> std::io::Result<Vec<(String, String)>> {
    use std::io::Read;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    let mut out = Vec::new();
    for entry in tar.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_string_lossy().to_string();
        let path = path.trim_start_matches("./").to_string();
        let Some(name) = path.strip_prefix(".github/workflows/") else {
            continue;
        };
        let yaml = std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e == "yml" || e == "yaml");
        if name.contains('/') || !yaml {
            continue;
        }
        if entry.header().entry_type() != tar::EntryType::Regular || entry.size() > 512 * 1024 {
            continue;
        }
        let mut text = String::new();
        if entry.read_to_string(&mut text).is_ok() {
            out.push((path, text));
        }
    }
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests;
