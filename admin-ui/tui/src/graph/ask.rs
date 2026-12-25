//! What this client asks a box, each a document in `ask/`.

use serde_json::Value;

use super::Question;

/// A root field of the box's GraphQL API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ask {
    Whoami,
    Settings,
    BoxStatus,
    BoxState,
    Storage,
    StorageDisks,
    AppsList,
    EdgeStatus,
    ConfigHistory,
    BackupStatus,
    OptionsList,
    CredentialsList,
    AgentTools,
    StorageGrow,
    StorageDiskAdd,
    AppRemove,
    ConfigSync,
    ConfigUpdateNow,
    BackupRun,
    EdgePath,
    SettingsApply,
    DeviceBackups,
    CredentialRotate,
}

impl Ask {
    /// The document as it is sent.
    #[must_use]
    pub fn document(self) -> &'static str {
        match self {
            Ask::Whoami => include_str!("ask/whoami.graphql"),
            Ask::Settings => include_str!("ask/settings.graphql"),
            Ask::BoxStatus => include_str!("ask/box-status.graphql"),
            Ask::BoxState => include_str!("ask/box-state.graphql"),
            Ask::Storage => include_str!("ask/storage.graphql"),
            Ask::StorageDisks => include_str!("ask/storage-disks.graphql"),
            Ask::AppsList => include_str!("ask/apps-list.graphql"),
            Ask::EdgeStatus => include_str!("ask/edge-status.graphql"),
            Ask::ConfigHistory => include_str!("ask/config-history.graphql"),
            Ask::BackupStatus => include_str!("ask/backup-status.graphql"),
            Ask::OptionsList => include_str!("ask/options-list.graphql"),
            Ask::CredentialsList => include_str!("ask/credentials-list.graphql"),
            Ask::AgentTools => include_str!("ask/agent-tools.graphql"),
            Ask::StorageGrow => include_str!("ask/storage-grow.graphql"),
            Ask::StorageDiskAdd => include_str!("ask/storage-disk-add.graphql"),
            Ask::AppRemove => include_str!("ask/app-remove.graphql"),
            Ask::ConfigSync => include_str!("ask/config-sync.graphql"),
            Ask::ConfigUpdateNow => include_str!("ask/config-update-now.graphql"),
            Ask::BackupRun => include_str!("ask/backup-run.graphql"),
            Ask::EdgePath => include_str!("ask/edge-path.graphql"),
            Ask::SettingsApply => include_str!("ask/settings-apply.graphql"),
            Ask::DeviceBackups => include_str!("ask/device-backups.graphql"),
            Ask::CredentialRotate => include_str!("ask/credential-rotate.graphql"),
        }
    }

    /// The document with `variables`, an object or null for none.
    #[must_use]
    pub fn with(self, variables: Value) -> Question {
        Question::new(self.document(), variables)
    }
}
