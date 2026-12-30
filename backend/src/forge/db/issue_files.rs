//! The files people send with the issues of a project.

use super::{new_token, Store};
use losos_db::{params, OptionalExtension};
use losos_forge_core::records::ProjectFile;

impl Store {
    /// The id of a file still to be sent.
    pub(crate) fn new_file_id() -> anyhow::Result<String> {
        new_token()
    }

    pub(crate) fn add_project_file(
        &self,
        file: &ProjectFile,
        sender_id: Option<i64>,
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO project_files (uuid, project_id, sender_id, name, size, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                file.uuid(),
                file.project_id(),
                sender_id,
                file.name(),
                file.size(),
                crate::forge::now()
            ],
        )?;
        Ok(())
    }

    pub(crate) fn project_file(&self, uuid: &str) -> anyhow::Result<Option<ProjectFile>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT uuid, project_id, name, size FROM project_files WHERE uuid = ?1",
                [uuid],
                |row| {
                    Ok(ProjectFile::build()
                        .uuid(row.get(0)?)
                        .project_id(row.get(1)?)
                        .name(row.get(2)?)
                        .size(row.get(3)?)
                        .done())
                },
            )
            .optional()?)
    }
}
