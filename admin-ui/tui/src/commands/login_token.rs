//! The token an edge's login keeps, and the key that signs with it: on the
//! login screen in a terminal, from stdin in a script.

use losos_access::UserKey;

use super::{Io, Served};
use crate::problem::{Problem, Result};
use crate::prompt::read_piped;
use crate::theme::Theme;
use crate::tr;
use crate::tui::login::{KeyChoice, Login};
use crate::tui::term;
use crate::vault::group_fingerprint;

impl Io {
    /// The token and the key, asked for on the login screen.
    pub(super) fn ask_token(
        url: &str,
        served: &Served,
        keys: &[UserKey],
        confirmed: bool,
        key_fingerprint: Option<String>,
        theme: Theme,
    ) -> Result<(String, String)> {
        let choices = keys
            .iter()
            .map(|k| KeyChoice {
                fingerprint: k.fingerprint().to_string(),
                user_ids: k.user_ids().to_vec(),
            })
            .collect();
        let mut screen = Login::new(
            url.to_string(),
            served.kind,
            served.fingerprint.clone(),
            choices,
            confirmed,
            key_fingerprint,
        );
        term::run(&mut screen, theme)?;
        let Some(Some(answer)) = screen.outcome else {
            return Err(Problem::cancelled());
        };
        Ok((answer.token, answer.key_fingerprint))
    }

    /// A script: the fingerprint is confirmed on the command line, the token
    /// comes on stdin, the key is named or is the only one.
    pub(super) fn piped_token(
        &mut self,
        served: &Served,
        keys: &[UserKey],
        confirmed: bool,
        key_fingerprint: Option<String>,
    ) -> Result<(String, String)> {
        if !confirmed {
            return Err(Problem::new(
                "losos::host_key",
                tr!(
                    "tui.login.needsFingerprint",
                    served = group_fingerprint(&served.fingerprint)
                ),
            ));
        }
        let token = read_piped(&mut self.stdin)?;
        let key = match key_fingerprint {
            Some(key) => key,
            None if keys.len() > 1 => {
                return Err(Problem::new("losos::key", tr!("tui.login.whichKeyFlag")));
            }
            None => keys[0].fingerprint().to_string(),
        };
        Ok((token, key))
    }
}
