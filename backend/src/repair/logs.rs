//! The end of a broken service's log.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::Command;

use losos_repair_core::{Kind, Service};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde_json::json;

use super::job::Job;
use super::OnBox;
use crate::docker::{Account, Daemon};
use crate::jobs::JobEngine;
use crate::tag::State;
use losos_visibility::Visibility;

/// How much is read, before the rules pick a few lines.
enum Most {
    Bytes = 64 * 1024,
}

impl OnBox {
    /// Empty when somebody graded this log above public, as they can for
    /// `LosOS` Tag.
    pub(super) fn log_of(&self, service: &Service) -> String {
        let (kind, id) = (service.kind(), service.id().as_str());
        let unit = Self::unit(kind, id);
        let graded = self.tag().state();
        let names = [&unit, &format!("{unit}.service"), id];
        let is_open = names
            .iter()
            .all(|name| State::allowed(Visibility::Public, graded.area_of("logs", name)));
        if !is_open {
            return String::new();
        }
        match (self.job(kind, id), kind) {
            (Job::Worked, _) => self.of_containers(kind, id),
            (_, Kind::App) => Self::end_of(&crate::io_backend::apps_dir().join(id).join("job.log")),
            (_, Kind::Store) => Self::journal(&unit),
        }
    }

    fn end_of(path: &Path) -> String {
        let read = || -> std::io::Result<Vec<u8>> {
            let mut file = std::fs::File::open(path)?;
            let length = file.metadata()?.len();
            file.seek(SeekFrom::Start(length.saturating_sub(Most::Bytes as u64)))?;
            let mut end = Vec::new();
            file.take(Most::Bytes as u64).read_to_end(&mut end)?;
            Ok(end)
        };
        String::from_utf8_lossy(&read().unwrap_or_default()).into_owned()
    }

    fn journal(unit: &str) -> String {
        let out = Command::new("journalctl")
            .args(["--quiet", "--no-pager", "--output=cat", "--lines=200"])
            .arg(format!("_SYSTEMD_UNIT={unit}.service"))
            .output();
        out.map_or_default(|out| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// What its containers wrote, asked of its account's Docker.
    fn of_containers(&self, kind: Kind, id: &str) -> String {
        let rows = self.api().services();
        let row = rows.iter().find(|row| row.kind() == kind && row.id() == id);
        let Some(account) = row.and_then(|row| Account::named(row.account())) else {
            return String::new();
        };
        let daemon = Daemon::of(account);
        let stack = match kind {
            Kind::App => format!("app-{id}"),
            Kind::Store => format!("store-{id}"),
        };
        let filters = json!({ "label": [format!("com.docker.stack.namespace={stack}")] });
        let filters = filters.to_string();
        let filters = utf8_percent_encode(&filters, NON_ALPHANUMERIC);
        let found = daemon.expect_ok("GET", &format!("/services?filters={filters}"), None);
        let found = found.unwrap_or_default();
        let services = found.as_array().into_iter().flatten();
        let logs = services
            .filter_map(|service| service["ID"].as_str())
            .filter_map(|service| daemon.logs(service).ok())
            .map(|logs| logs.text().clone());
        logs.collect::<Vec<_>>().join("\n")
    }
}
