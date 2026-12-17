//! Files attached to issues, copied out of Forgejo's data.

use super::{int, mapped, text, time, Run};
use rusqlite::params;
use std::path::Path;

impl Run<'_, '_> {
    /// Copy each attachment of an imported issue into `attachments`.
    pub(super) fn attachments(&mut self, from: &Path, attachments: &Path) -> anyhow::Result<()> {
        for row in &self.tables["attachment"] {
            let uuid = text(row, "uuid");
            let name = text(row, "name");
            let valid = uuid.len() >= 3 && uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
            if !valid {
                self.report
                    .note(format!("The attachment \"{name}\" had no usable id."));
                continue;
            }
            let Some(issue) = mapped(self.tx, "issue", int(row, "issue_id"))? else {
                if int(row, "release_id") > 0 {
                    self.report.note(format!(
                        "The release file \"{name}\" was left out (LosOS Repos has no releases); \
                         it is in the copy of Forgejo's attachments."
                    ));
                } else {
                    self.report.note(format!(
                        "The attachment \"{name}\" of an issue that was left out."
                    ));
                }
                continue;
            };
            let source = from
                .join("attachments")
                .join(&uuid[0..1])
                .join(&uuid[1..2])
                .join(&uuid);
            if !source.is_file() {
                self.report.note(format!(
                    "The attachment \"{name}\" had a record but no file in Forgejo's data."
                ));
                continue;
            }
            std::fs::create_dir_all(attachments)?;
            let target = attachments.join(&uuid);
            if !target.is_file() {
                std::fs::copy(&source, &target)?;
            }
            let comment = match int(row, "comment_id") {
                0 => None,
                c => mapped(self.tx, "comment", c)?,
            };
            self.tx.execute(
                "INSERT OR IGNORE INTO attachments (uuid, issue_id, comment_id, name, size, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    uuid,
                    issue,
                    comment,
                    name,
                    int(row, "size"),
                    time(row, "created_unix")
                ],
            )?;
            self.report.count("attachment");
        }

        Ok(())
    }
}
