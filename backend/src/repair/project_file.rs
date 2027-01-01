//! Running a service from its project's own Compose file, which the rules
//! have already made into one for this box.

use std::path::Path;

use anyhow::Context as _;
use losos_repair_core::{Kind, ProjectFile, Service};
use serde_json::{json, Value};

use super::undo::Undo;
use super::OnBox;
use crate::apps::AppEditor;
use crate::compose::AppSource;
use crate::store::ServiceEditor;

impl OnBox {
    /// The file a Store service runs from, the Store's as long as nobody
    /// wrote one, with its passwords in the files beside it.
    fn stores_source(&self, id: &str) -> anyhow::Result<AppSource> {
        let view = self
            .backend()
            .serialized(|losos| ServiceEditor::new(id).open(losos, true))?;
        let files = view["files"].as_object().into_iter().flatten();
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let files = files.map(|(path, value)| (path.clone(), text(value)));
        Ok(AppSource::new(text(&view["compose"]), files.collect()))
    }

    /// The files of the service as it is now, under another Compose file.
    fn with_compose(&self, service: &Service, compose: String) -> anyhow::Result<AppSource> {
        let files = match service.kind() {
            Kind::App => {
                let files = Self::source(service.id()).join("files");
                let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
                Self::files(&files, Path::new(""))?
                    .iter()
                    .map(|(path, value)| (path.clone(), text(value)))
                    .collect()
            }
            Kind::Store => self.stores_source(service.id())?.files().clone(),
        };
        Ok(AppSource::new(compose, files))
    }

    pub(super) fn settled_file(&self, service: &Service) -> anyhow::Result<Value> {
        match service.kind() {
            Kind::App => Ok(service.compose().clone()),
            Kind::Store => Self::read(self.stores_source(service.id())?.compose()),
        }
    }

    /// The check a person's own file goes through in the editor.
    pub(super) fn check(&self, service: &Service, compose: &Value) -> anyhow::Result<()> {
        let source = self.with_compose(service, serde_yaml::to_string(compose)?)?;
        let id = service.id();
        self.backend()
            .serialized(|losos| match service.kind() {
                Kind::App => AppEditor::new(id).check(losos, &source),
                Kind::Store => ServiceEditor::new(id).check(losos, &source, true),
            })
            .map(|_| ())
    }

    /// The file as it is kept, with a line for whoever opens it.
    pub(super) fn written(file: &ProjectFile) -> anyhow::Result<String> {
        let page: String = file.page().split_whitespace().collect();
        let compose = serde_yaml::to_string(file.compose())?;
        Ok(format!(
            "# From {page}\n# The box changed it to fit here and kept your passwords and data.\n{compose}"
        ))
    }

    pub(super) fn run_project(&self, service: &Service, file: &ProjectFile) -> anyhow::Result<()> {
        self.ensure_same(service)?;
        let (kind, id) = (service.kind(), service.id());
        let text = Self::written(file)?;
        if kind == Kind::App {
            let (before, after) = self.app_swap(id, &text)?;
            return self.try_out(kind, id, before, None, || self.write_app(&after));
        }
        let source = self.with_compose(service, text)?;
        let revision = Some(source.revision());
        self.try_out(kind, id, json!({}), revision, || {
            self.backend()
                .serialized(|losos| ServiceEditor::new(id).save(losos, &source, None, true))
                .map(|_| ())
        })
    }

    /// Keeps what was there before, then writes the change.
    pub(super) fn try_out(
        &self,
        kind: Kind,
        id: &str,
        before: Value,
        project: Option<String>,
        write: impl FnOnce() -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let undo = Undo::new(kind.as_str().into(), id.into(), before, project);
        self.undo().write(&undo)?;
        write().inspect_err(|_| self.undo().remove())
    }

    /// The Store's own file again, unless a person wrote another one since.
    pub(super) fn drop_project(&self, id: &str, revision: &str) -> anyhow::Result<()> {
        self.backend().serialized(|losos| {
            let editor = ServiceEditor::new(id);
            let now = editor.open(losos, true).context("the service is gone")?;
            if now["own"] == true && now["revision"] == revision {
                editor.reset(losos, true)?;
            }
            Ok(())
        })
    }
}
