//! The marks LosOS Login reads in the people file, kept in step.

// `losos-two-factor` marks who has a second factor, so it is asked for;
// `losos-locked` marks whom a rule holds to their own account. Kept in step
// every few seconds, since a person adds a passkey on LosOS Login's own page
// and a password runs out on its own, and at once after every change made
// here.

use crate::http::people::shared::SharedPeopleRoutes;
use crate::http::Api;
use actix_web::web;

/// The marks LosOS Login reads in the people file, kept in step.
pub(in crate::http) struct LoginMarks;

impl LoginMarks {
    /// A person's standing under the rules, at `now`.
    pub(in crate::http) fn login_standing(
        api: &Api,
        name: &str,
        rules: crate::login::Rules,
        now: u64,
    ) -> (crate::login::Factors, u64, Vec<crate::login::Reason>) {
        let factors = api.login.factors(name);
        let set_at = api.login.password_set(name, now);
        let reasons = crate::login::reasons(rules, &factors, set_at, now);
        (factors, set_at, reasons)
    }

    /// `name` has just set a password: the date the rule counts from, then the
    /// marks, so a person held for an old password is let go at once.
    pub(in crate::http) fn note_password(api: &Api, name: &str) {
        if let Err(e) = api.login.record_password(name, crate::login::now()) {
            tracing::warn!(error = ?e, "could not record when a password was set");
        }
        Self::reconcile_login(api);
    }

    /// Bring every person's marks in step with the rules and their factors.
    pub(in crate::http) fn reconcile_login(api: &Api) {
        if !api.people.headers() {
            return;
        }
        let people = match api.people.list() {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(error = ?e, "the people file could not be read");
                return;
            }
        };
        let marks = match api.login.marks(&people, crate::login::now()) {
            Ok(marks) => marks,
            Err(e) => {
                // The marks stay: without them a password alone would do.
                tracing::warn!(error = ?e, "LosOS Login's second factors could not be read");
                return;
            }
        };
        if let Err(e) = api.people.set_marks(&marks) {
            tracing::warn!(error = ?e, "LosOS Login's marks could not be written");
        }
    }

    /// End the mutes and suspensions whose time has come. A suspended person
    /// never reaches this daemon (LosOS Login turns them away), so it is a
    /// timer that lets them back in.
    fn lift_due(api: &Api) {
        let now = crate::login::now();
        if let Err(e) = api.moderation.lift_due(now, |name| api.people.lift(name)) {
            tracing::warn!(error = ?e, "the moderation file could not be read");
        }
    }

    /// The thread that keeps the marks in step.
    pub(in crate::http) fn start_login_marks(api: web::Data<Api>) {
        if !api.people.headers() {
            return;
        }
        std::thread::spawn(move || loop {
            Self::reconcile_login(&api);
            Self::lift_due(&api);
            SharedPeopleRoutes::release(&api);
            std::thread::sleep(std::time::Duration::from_secs(10));
        });
    }

    /// Give LosOS Cloud and LosOS Repos LosOS Login's name and address for
    /// everyone (`only` none) or one person, in the background: either app may
    /// still be starting, so whoever is left is asked again for a while.
    pub(in crate::http) fn sync_names_later(api: web::Data<Api>, only: Option<String>) {
        if !api.people.headers() {
            return;
        }
        std::thread::spawn(move || {
            let mut backend = api.backend.clone();
            let mut done = std::collections::BTreeSet::new();
            for round in 0..40 {
                if round > 0 {
                    std::thread::sleep(std::time::Duration::from_secs(30));
                }
                let Ok(people) = api.people.list() else {
                    continue;
                };
                let mut left = false;
                for person in people {
                    if only.as_ref().is_some_and(|n| *n != *person.name())
                        || done.contains(person.name())
                    {
                        continue;
                    }
                    if crate::app_names::sync(&mut backend, &crate::app_names::profile(&person)) {
                        done.insert(person.name().clone());
                    } else {
                        left = true;
                    }
                }
                if !left {
                    return;
                }
            }
        });
    }
}
