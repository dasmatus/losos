//! The box itself: what it is, its edge, settings, backups and storage.

mod t3code_edge;

use super::{
    delete_backup_target, get_backup, get_credentials, get_edge, get_edge_watch, get_me,
    get_settings, get_state, get_status, get_storage, get_storage_disks, post_apply,
    post_backup_restore, post_backup_run, post_backup_target, post_backup_target_bought,
    post_change, post_credential_rotate, post_edge_cluster, post_edge_manage, post_edge_path,
    post_erase, post_erase_cancel, post_factory_reset, post_grow, post_set_password,
    post_storage_disks, Routes,
};
use actix_web::web;

impl Routes {
    /// What the box is, its edge, settings, backups and storage.
    pub(super) fn box_settings(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/me", web::get().to(get_me))
            .route("/api/state", web::get().to(get_state))
            .route("/api/settings", web::get().to(get_settings))
            .route("/api/status", web::get().to(get_status))
            .route("/api/edge", web::get().to(get_edge))
            .route("/api/edge/watch", web::get().to(get_edge_watch))
            .route("/api/edge/manage", web::post().to(post_edge_manage))
            .route("/api/edge/cluster", web::post().to(post_edge_cluster))
            .route("/api/edge/path", web::post().to(post_edge_path))
            .route("/api/change", web::post().to(post_change))
            .route("/api/apply", web::post().to(post_apply))
            .route("/api/factory-reset", web::post().to(post_factory_reset))
            .route("/api/backup", web::get().to(get_backup))
            .route("/api/credentials", web::get().to(get_credentials))
            .route(
                "/api/credentials/{name}/rotate",
                web::post().to(post_credential_rotate),
            )
            .route("/api/backup/target", web::post().to(post_backup_target))
            .route("/api/backup/target", web::delete().to(delete_backup_target))
            .route(
                "/api/backup/target/bought",
                web::post().to(post_backup_target_bought),
            )
            .route("/api/backup/run", web::post().to(post_backup_run))
            .route("/api/backup/restore", web::post().to(post_backup_restore))
            .route("/api/erase", web::post().to(post_erase))
            .route("/api/erase/cancel", web::post().to(post_erase_cancel))
            .route("/api/storage", web::get().to(get_storage))
            .route("/api/grow", web::post().to(post_grow))
            .route("/api/storage/disks", web::get().to(get_storage_disks))
            .route("/api/storage/disks", web::post().to(post_storage_disks))
            .route("/api/set-password", web::post().to(post_set_password));
        Routes::swarm(cfg);
        Routes::t3code(cfg);
    }
}
