//! People: accounts, roles, moderation and profiles; then the devices
//! they sign in with and the directory joined computers read.

use super::{
    delete_account_banner, delete_account_picture, delete_device_directory, get_account,
    get_device_directory, get_directory_people, get_moderation, get_people, get_pictures,
    get_pictures_sender, get_profile, get_profile_image, get_profiles, get_recovery, get_schizo,
    get_windows, password_rules::Wanted, post_account, post_account_profile, post_device,
    post_device_backups, post_device_directory, post_directory_jobs, post_login_device_ack,
    post_login_device_duress, post_login_device_self, post_moderation_mute, post_moderation_report,
    post_moderation_suspend, post_moderation_unmute, post_moderation_unsuspend, post_people_age,
    post_people_profile_clear, post_people_rules, post_people_vouch, post_person,
    post_person_access, post_person_factors_reset, post_person_password, post_person_remove,
    post_pictures, post_pictures_trust, post_report, post_roles, post_roles_remove, post_schizo,
    post_windows, profile_page::ProfilePage, put_account_banner, put_account_picture, Routes,
};
use actix_web::web;

impl Routes {
    /// Accounts, roles, moderation, pictures and profiles.
    pub(super) fn people(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/people", web::get().to(get_people))
            .route("/api/people", web::post().to(post_person))
            .route("/api/people/vouch", web::post().to(post_people_vouch))
            .route("/api/people/access", web::post().to(post_person_access))
            .route("/api/people/password", web::post().to(post_person_password))
            .route("/api/people/remove", web::post().to(post_person_remove))
            .route("/api/people/rules", web::post().to(post_people_rules))
            .route("/api/roles", web::post().to(post_roles))
            .route("/api/roles/remove", web::post().to(post_roles_remove))
            .route("/api/reports", web::post().to(post_report))
            .route("/api/moderation", web::get().to(get_moderation))
            .route(
                "/api/moderation/reports/{id}",
                web::post().to(post_moderation_report),
            )
            .route("/api/moderation/mute", web::post().to(post_moderation_mute))
            .route(
                "/api/moderation/unmute",
                web::post().to(post_moderation_unmute),
            )
            .route(
                "/api/moderation/suspend",
                web::post().to(post_moderation_suspend),
            )
            .route(
                "/api/moderation/unsuspend",
                web::post().to(post_moderation_unsuspend),
            )
            .route(
                "/api/people/two-factor/reset",
                web::post().to(post_person_factors_reset),
            )
            .route("/api/account", web::get().to(get_account))
            .route("/api/account", web::post().to(post_account))
            .route("/api/windows", web::get().to(get_windows))
            .route("/api/windows", web::post().to(post_windows))
            .route("/api/account/profile", web::post().to(post_account_profile))
            .configure(ProfilePage::routes)
            .configure(Wanted::routes)
            .route("/api/pictures", web::get().to(get_pictures))
            .route("/api/pictures", web::post().to(post_pictures))
            .route("/api/pictures/trust", web::post().to(post_pictures_trust))
            .route("/api/pictures/sender", web::get().to(get_pictures_sender))
            .route("/api/people/age", web::post().to(post_people_age))
            .route("/api/account/picture", web::put().to(put_account_picture))
            .route(
                "/api/account/picture",
                web::delete().to(delete_account_picture),
            )
            .route("/api/account/banner", web::put().to(put_account_banner))
            .route(
                "/api/account/banner",
                web::delete().to(delete_account_banner),
            )
            .route("/api/profiles", web::get().to(get_profiles))
            .route("/api/profiles/{name}", web::get().to(get_profile))
            .route(
                "/api/profiles/{name}/{kind}",
                web::get().to(get_profile_image),
            )
            .route(
                "/api/people/profile/clear",
                web::post().to(post_people_profile_clear),
            );
    }

    /// Recovery, schizo mode, sign-in devices, computers and the directory.
    pub(super) fn devices(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/recovery", web::get().to(get_recovery))
            .route("/api/schizo", web::get().to(get_schizo))
            .route("/api/schizo", web::post().to(post_schizo))
            .route(
                "/api/login-devices/self",
                web::post().to(post_login_device_self),
            )
            .route(
                "/api/login-devices/self/ack",
                web::post().to(post_login_device_ack),
            )
            .route(
                "/api/login-devices/self/duress",
                web::post().to(post_login_device_duress),
            )
            .service(
                web::resource("/api/devices/backups")
                    .app_data(crate::losos::device_backups::ask::Ask::config())
                    .route(web::post().to(post_device_backups)),
            )
            .route(
                "/api/devices/directory",
                web::get().to(get_device_directory),
            )
            .route(
                "/api/devices/directory",
                web::post().to(post_device_directory),
            )
            .route(
                "/api/devices/directory/{id}",
                web::delete().to(delete_device_directory),
            )
            .route("/api/directory/people", web::get().to(get_directory_people))
            // Written out, as every route here is, so the sections test
            // reads them; `directory::JOBS_*_ROUTE` are the same strings.
            .route(
                "/api/directory/jobs/claim",
                web::post().to(post_directory_jobs),
            )
            .route(
                "/api/directory/jobs/report",
                web::post().to(post_directory_jobs),
            )
            .route("/api/devices/{kind}", web::post().to(post_device));
    }
}
