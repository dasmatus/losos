//! Authenticator apps: only SHA1, six digits and 30 seconds can be taken,
//! as that is all LosOS Login checks. The secret is opened, read from its
//! base32 text and sealed for the same person under LosOS Login's key. The
//! current step is taken as used, so a code just typed into Authelia is
//! not good a second time here.

use super::carry::Carry;
use super::report::{Kind, Reason, Report};
use super::source::App;
use crate::signon::factor::rows::Rows;
use crate::signon::factor::totp::{Shape, Totp};

impl Carry {
    pub(super) fn apps(&self, rows: &Rows<'_>, report: &mut Report) -> anyhow::Result<()> {
        for app in self.source().apps()? {
            *report.apps_mut().found_mut() += 1;
            if rows.app(app.name())?.is_some() {
                *report.apps_mut().present_mut() += 1;
                continue;
            }
            let secret = match self.open_app(&app) {
                Ok(secret) => secret,
                Err(why) => {
                    report.skip_with(Kind::App, app.name(), None, why);
                    continue;
                }
            };
            let sealed = self.seal().seal(app.name(), &secret)?;
            if rows.carry_app(app.name(), &sealed, Totp::step_of(self.now()), self.now())? {
                *report.apps_mut().carried_mut() += 1;
            } else {
                *report.apps_mut().present_mut() += 1;
            }
        }
        Ok(())
    }

    /// The raw secret of `app`, or why it cannot be carried.
    fn open_app(&self, app: &App) -> Result<Vec<u8>, (Reason, Option<String>)> {
        let digits = i64::try_from(Shape::Digits.value()).unwrap_or(6);
        let period = i64::try_from(Shape::Period.value()).unwrap_or(30);
        let default = app.algorithm().eq_ignore_ascii_case("SHA1")
            && app.digits() == digits
            && app.period() == period;
        if !default {
            let shape = format!(
                "{}, {} digits, {} s",
                app.algorithm(),
                app.digits(),
                app.period()
            );
            return Err((Reason::NotDefaultApp, Some(shape)));
        }
        let aad = self
            .key()
            .scheme()
            .aad("totp_configurations", "secret", app.name(), None);
        let text = self
            .key()
            .open(app.sealed(), &aad)
            .ok_or((Reason::Unreadable, None))?;
        let text = String::from_utf8(text).map_err(|_| (Reason::NotBase32, None))?;
        super::base32::Base32::decode(&text).ok_or((Reason::NotBase32, None))
    }
}
