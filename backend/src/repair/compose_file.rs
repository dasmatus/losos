//! An app's settings: its Compose file, changed in place so that its
//! comments and order stay.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Context as _;
use losos_repair_core::{Kind, Proposal, Service};
use serde_json::{json, Value};

use super::OnBox;
use crate::apps::{AppEditor, AppKind, ComposeRequest, Record};
use crate::losos::Losos;

impl OnBox {
    pub(super) fn source(id: &str) -> PathBuf {
        crate::io_backend::apps_dir().join(id).join("source")
    }

    fn record(&self, id: &str) -> anyhow::Result<Option<Record>> {
        let records = self.backend().serialized(Losos::load_app_records)?;
        Ok(Record::of(&records, id).cloned())
    }

    /// The app called `id`, or nothing when there is none with a file.
    pub(super) fn app(&self, id: &str) -> anyhow::Result<Option<Service>> {
        let Some(record) = self
            .record(id)?
            .filter(|one| one.kind() == AppKind::Compose)
        else {
            return Ok(None);
        };
        let text = std::fs::read_to_string(Self::source(id).join("compose.yaml"))?;
        let row = record.view();
        let said = |key: &str| row[key].as_str().unwrap_or_default().to_string();
        let name = Some(said("title")).filter(|title| !title.is_empty());
        let service = Service::build()
            .kind(Kind::App)
            .id(id.to_string())
            .name(name.unwrap_or_else(|| id.to_string()))
            .reason(said("message"))
            .compose(Self::read(&text)?)
            .mark(Self::mark(&text));
        Ok(Some(service.done()))
    }

    /// YAML as the box reads it, merge keys followed.
    pub(super) fn read(text: &str) -> anyhow::Result<Value> {
        let mut doc: serde_yaml::Value = serde_yaml::from_str(text)?;
        doc.apply_merge()?;
        Ok(serde_json::to_value(doc)?)
    }

    /// What is sent to install the app as it is, and as `proposal` has it.
    pub(super) fn app_change(
        &self,
        id: &str,
        proposal: &Proposal,
    ) -> anyhow::Result<(Value, Value)> {
        let text = std::fs::read_to_string(Self::source(id).join("compose.yaml"))?;
        self.app_swap(id, &Self::edited(&text, proposal)?)
    }

    /// The same with the whole file replaced by `changed`.
    pub(super) fn app_swap(&self, id: &str, changed: &str) -> anyhow::Result<(Value, Value)> {
        let record = self.record(id)?.context("the app is gone")?;
        let text = std::fs::read_to_string(Self::source(id).join("compose.yaml"))?;
        let files = Self::files(&Self::source(id).join("files"), Path::new(""))?;
        let sent = |compose: &str| {
            json!({
                "release": id,
                "title": record.view()["title"],
                "compose": compose,
                "files": files,
            })
        };
        let (mut before, mut after) = (sent(&text), sent(changed));
        // Each is saved only over the other, never over what a person wrote
        // in the meantime.
        let revision = |one: &Value| anyhow::Ok(ComposeRequest::parse(one)?.source().revision());
        let (old, new) = (revision(&before)?, revision(&after)?);
        before["revision"] = json!(new);
        after["revision"] = json!(old);
        Ok((before, after))
    }

    /// The files beside it, by their path from it.
    pub(super) fn files(
        dir: &Path,
        below: &Path,
    ) -> anyhow::Result<serde_json::Map<String, Value>> {
        let mut found = serde_json::Map::new();
        let here = dir.join(below);
        if !here.exists() {
            return Ok(found);
        }
        for entry in std::fs::read_dir(&here)? {
            let entry = entry?;
            let path = below.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                found.extend(Self::files(dir, &path)?);
            } else {
                let text = std::fs::read_to_string(entry.path())?;
                found.insert(path.to_string_lossy().into_owned(), json!(text));
            }
        }
        Ok(found)
    }

    /// `text` with the changes made by `yq`, checked against the same
    /// changes made here. They differ where a file repeats itself by
    /// anchors, and such a file is left to a person.
    pub(super) fn edited(text: &str, proposal: &Proposal) -> anyhow::Result<String> {
        let mut changed = text.to_string();
        for edit in proposal.edits() {
            let place = edit.expression().context("a name yq cannot be given")?;
            let (expression, value) = match edit.value() {
                Some(value) => (format!("{place} = env(REPAIR)"), value.to_string()),
                None => (format!("del({place})"), String::new()),
            };
            changed = Self::yq(&expression, &value, &changed)?;
        }
        let same = Self::read(&changed)? == proposal.over(&Self::read(text)?);
        anyhow::ensure!(
            same,
            "the change would alter more of the file than it names"
        );
        Ok(changed)
    }

    fn yq(expression: &str, value: &str, text: &str) -> anyhow::Result<String> {
        use std::io::Write as _;
        let mut yq = Command::new("yq")
            .arg(expression)
            .env("REPAIR", value)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .context("running yq (is it on lososd's unit path?)")?;
        yq.stdin
            .take()
            .context("yq's input")?
            .write_all(text.as_bytes())?;
        let out = yq.wait_with_output()?;
        anyhow::ensure!(out.status.success(), "yq ended with {}", out.status);
        Ok(String::from_utf8(out.stdout)?)
    }

    /// Whether a person changed the app after a repair did: its file is not
    /// the one `before` may be saved over.
    pub(super) fn is_edited_since(&self, id: &str, before: &Value) -> bool {
        let now = self
            .backend()
            .serialized(|losos| AppEditor::new(id).source(losos));
        match (now, before["revision"].as_str()) {
            (Ok(Some(now)), Some(expected)) => now.revision() != expected,
            _ => false,
        }
    }

    /// The same way a file saved on the Apps page goes.
    pub(super) fn write_app(&self, settings: &Value) -> anyhow::Result<()> {
        let request = ComposeRequest::parse(settings)?;
        self.backend()
            .serialized(|losos| crate::apps::cmd_app_compose(losos, &request))
            .map(|_| ())
    }
}
