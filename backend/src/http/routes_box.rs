//! The box itself: what it is, its edge, settings, backups and storage.

use crate::http::account::password::OwnPassword;
use crate::http::me::Me;
use crate::http::system::backup::BackupRoutes;
use crate::http::system::credentials::CredentialRoutes;
use crate::http::system::edge::EdgeRoutes;
use crate::http::system::edge_approval::EdgeApproval;
use crate::http::system::state::BoxState;
use crate::http::system::storage::StorageRoutes;
mod t3code_edge;
mod t3code_env;

use super::Routes;
use actix_web::web;

impl Routes {
    /// What the box is, its edge, settings, backups and storage.
    pub(super) fn box_settings(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/me", web::get().to(Me::get_me))
            .route("/api/state", web::get().to(BoxState::get_state))
            .route("/api/settings", web::get().to(BoxState::get_settings))
            .route("/api/status", web::get().to(BoxState::get_status))
            .route("/api/edge", web::get().to(EdgeRoutes::get_edge))
            .route(
                "/api/edge/changes",
                web::get().to(EdgeRoutes::get_edge_changes),
            )
            .route("/api/edge/watch", web::get().to(EdgeRoutes::get_edge_watch))
            .route(
                "/api/edge/cluster",
                web::post().to(EdgeRoutes::post_edge_cluster),
            )
            .route("/api/edge/path", web::post().to(EdgeRoutes::post_edge_path))
            .route("/api/edge/approval", web::post().to(EdgeApproval::post))
            .route("/api/change", web::post().to(BoxState::post_change))
            .route("/api/apply", web::post().to(BoxState::post_apply))
            .route(
                "/api/factory-reset",
                web::post().to(BoxState::post_factory_reset),
            )
            .route("/api/backup", web::get().to(BackupRoutes::get_backup))
            .route(
                "/api/credentials",
                web::get().to(CredentialRoutes::get_credentials),
            )
            .route(
                "/api/credentials/{name}/rotate",
                web::post().to(CredentialRoutes::post_credential_rotate),
            )
            .route(
                "/api/backup/target",
                web::post().to(BackupRoutes::post_backup_target),
            )
            .route(
                "/api/backup/target",
                web::delete().to(BackupRoutes::delete_backup_target),
            )
            .route(
                "/api/backup/target/bought",
                web::post().to(BackupRoutes::post_backup_target_bought),
            )
            .route(
                "/api/backup/run",
                web::post().to(BackupRoutes::post_backup_run),
            )
            .route(
                "/api/backup/restore",
                web::post().to(BackupRoutes::post_backup_restore),
            )
            .route("/api/erase", web::post().to(BackupRoutes::post_erase))
            .route(
                "/api/erase/cancel",
                web::post().to(BackupRoutes::post_erase_cancel),
            )
            .route("/api/storage", web::get().to(StorageRoutes::get_storage))
            .route("/api/grow", web::post().to(StorageRoutes::post_grow))
            .route(
                "/api/storage/disks",
                web::get().to(StorageRoutes::get_storage_disks),
            )
            .route(
                "/api/storage/disks",
                web::post().to(StorageRoutes::post_storage_disks),
            )
            .route(
                "/api/set-password",
                web::post().to(OwnPassword::post_set_password),
            );
        Routes::swarm(cfg);
        Routes::t3code(cfg);
    }
}
