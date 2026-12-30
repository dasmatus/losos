//! People: accounts, roles, moderation and profiles; then the devices
//! they sign in with and the directory joined computers read.

use super::{password_rules::Wanted, profile_page::ProfilePage, Routes};
use crate::http::account::images::ProfileImages;
use crate::http::account::own::Account;
use crate::http::account::pictures::PictureRoutes;
use crate::http::account::profiles::ProfileRoutes;
use crate::http::account::schizo::SchizoRoutes;
use crate::http::devices::credentials::DeviceCredentials;
use crate::http::devices::directory::DirectoryRoutes;
use crate::http::devices::jobs::ComputerJobs;
use crate::http::devices::login::LoginDevices;
use crate::http::people::access::PeopleAccess;
use crate::http::people::list::PeopleList;
use crate::http::people::moderation::ModerationView;
use crate::http::people::remove::PeopleRemoval;
use crate::http::people::reports::Reports;
use crate::http::people::roles::Roles;
use crate::http::people::rules::PeopleRules;
use crate::http::people::standing::Standing;
use crate::http::people::vouch::Vouching;
use crate::http::system::state::BoxState;
use actix_web::web;

impl Routes {
    /// People, roles and moderation.
    pub(super) fn people(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/people", web::get().to(PeopleList::get_people))
            .route("/api/people", web::post().to(PeopleList::post_person))
            .route(
                "/api/people/vouch",
                web::post().to(Vouching::post_people_vouch),
            )
            .route(
                "/api/people/access",
                web::post().to(PeopleAccess::post_person_access),
            )
            .route(
                "/api/people/password",
                web::post().to(PeopleAccess::post_person_password),
            )
            .route(
                "/api/people/remove",
                web::post().to(PeopleRemoval::post_person_remove),
            )
            .route(
                "/api/people/rules",
                web::post().to(PeopleRules::post_people_rules),
            )
            .route("/api/roles", web::post().to(Roles::post_roles))
            .route(
                "/api/roles/remove",
                web::post().to(Roles::post_roles_remove),
            )
            .route("/api/reports", web::post().to(ModerationView::post_report))
            .route(
                "/api/moderation",
                web::get().to(ModerationView::get_moderation),
            )
            .route(
                "/api/moderation/reports/{id}",
                web::post().to(Reports::post_moderation_report),
            )
            .route(
                "/api/moderation/mute",
                web::post().to(Standing::post_moderation_mute),
            )
            .route(
                "/api/moderation/unmute",
                web::post().to(Standing::post_moderation_unmute),
            )
            .route(
                "/api/moderation/suspend",
                web::post().to(Standing::post_moderation_suspend),
            )
            .route(
                "/api/moderation/unsuspend",
                web::post().to(Standing::post_moderation_unsuspend),
            )
            .route(
                "/api/people/two-factor/reset",
                web::post().to(PeopleRemoval::post_person_factors_reset),
            )
            .configure(crate::http::people::shared::SharedPeopleRoutes::routes)
            .configure(Self::accounts);
    }

    /// One's own account, pictures and profiles.
    fn accounts(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/account", web::get().to(Account::get_account))
            .route("/api/account", web::post().to(Account::post_account))
            .route(
                "/api/account/profile",
                web::post().to(ProfileRoutes::post_account_profile),
            )
            .configure(ProfilePage::routes)
            .configure(Wanted::routes)
            .route("/api/pictures", web::get().to(PictureRoutes::get_pictures))
            .route(
                "/api/pictures",
                web::post().to(PictureRoutes::post_pictures),
            )
            .route(
                "/api/pictures/trust",
                web::post().to(PictureRoutes::post_pictures_trust),
            )
            .route(
                "/api/pictures/sender",
                web::get().to(PictureRoutes::get_pictures_sender),
            )
            .route(
                "/api/people/age",
                web::post().to(PeopleRules::post_people_age),
            )
            .route(
                "/api/account/picture",
                web::put().to(ProfileImages::put_account_picture),
            )
            .route(
                "/api/account/picture",
                web::delete().to(ProfileImages::delete_account_picture),
            )
            .route(
                "/api/account/banner",
                web::put().to(ProfileImages::put_account_banner),
            )
            .route(
                "/api/account/banner",
                web::delete().to(ProfileImages::delete_account_banner),
            )
            .route("/api/profiles", web::get().to(ProfileRoutes::get_profiles))
            .route(
                "/api/profiles/{name}",
                web::get().to(ProfileRoutes::get_profile),
            )
            .route(
                "/api/profiles/{name}/{kind}",
                web::get().to(ProfileRoutes::get_profile_image),
            )
            .route(
                "/api/people/profile/clear",
                web::post().to(PeopleRules::post_people_profile_clear),
            );
    }

    /// Recovery, schizo mode, sign-in devices, computers and the directory.
    pub(super) fn devices(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/recovery", web::get().to(BoxState::get_recovery))
            .route("/api/schizo", web::get().to(SchizoRoutes::get_schizo))
            .route("/api/schizo", web::post().to(SchizoRoutes::post_schizo))
            .route(
                "/api/login-devices/self",
                web::post().to(LoginDevices::post_login_device_self),
            )
            .route(
                "/api/login-devices/self/ack",
                web::post().to(LoginDevices::post_login_device_ack),
            )
            .route(
                "/api/login-devices/self/duress",
                web::post().to(LoginDevices::post_login_device_duress),
            )
            .service(
                web::resource("/api/devices/backups")
                    .app_data(crate::losos::device_backups::ask::Ask::config())
                    .route(web::post().to(DeviceCredentials::post_device_backups)),
            )
            .route(
                "/api/devices/directory",
                web::get().to(DirectoryRoutes::get_device_directory),
            )
            .route(
                "/api/devices/directory",
                web::post().to(DirectoryRoutes::post_device_directory),
            )
            .route(
                "/api/devices/directory/{id}",
                web::delete().to(DirectoryRoutes::delete_device_directory),
            )
            .route(
                "/api/directory/people",
                web::get().to(DirectoryRoutes::get_directory_people),
            )
            // Written out, as every route here is, so the sections test
            // reads them; `directory::JOBS_*_ROUTE` are the same strings.
            .route(
                "/api/directory/jobs/claim",
                web::post().to(ComputerJobs::post_directory_jobs),
            )
            .route(
                "/api/directory/jobs/report",
                web::post().to(ComputerJobs::post_directory_jobs),
            )
            .route(
                "/api/devices/{kind}",
                web::post().to(DeviceCredentials::post_device),
            );
    }
}
