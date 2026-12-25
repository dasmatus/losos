//! The app addresses that only send the apps elsewhere.

use alloc::format;
use alloc::string::String;

/// Where an app address leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Redirect {
    To(String),
    /// A sign-in token that cannot be one.
    Missing,
}

impl Redirect {
    #[must_use]
    pub fn of(path: &str) -> Option<Redirect> {
        // The address the apps open the browser at: the web app's connect
        // page, which nginx puts behind LosOS Login.
        if let Some(token) = path.strip_prefix("/index.php/login/v2/flow/") {
            return Some(
                if token.chars().all(|letter| letter.is_ascii_alphanumeric()) {
                    Redirect::To(format!("/cloud/connect/{token}"))
                } else {
                    Redirect::Missing
                },
            );
        }
        // Login Flow v1, which the phone apps open in a web view: the same
        // page, which hands the app its password through a client address.
        if path == "/index.php/login/flow" {
            return Some(Redirect::To("/cloud/connect/v1".into()));
        }
        // The legacy web pages, as the apps link them: the web app instead.
        if matches!(path, "/index.php/apps/files" | "/index.php" | "/")
            || path.starts_with("/index.php/apps/files/")
        {
            return Some(Redirect::To("/cloud/".into()));
        }
        path.strip_prefix("/index.php/f/")
            .filter(|id| id.chars().all(|digit| digit.is_ascii_digit()))
            .map(|id| Redirect::To(format!("/cloud/files?fileid={id}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_addresses_lead_to_the_web_app() {
        let to = |path: &str| match Redirect::of(path) {
            Some(Redirect::To(there)) => there,
            other => std::format!("{other:?}"),
        };
        assert_eq!(to("/index.php/login/v2/flow/aB1"), "/cloud/connect/aB1");
        assert_eq!(
            Redirect::of("/index.php/login/v2/flow/a/b"),
            Some(Redirect::Missing)
        );
        assert_eq!(to("/index.php/login/flow"), "/cloud/connect/v1");
        assert_eq!(to("/index.php/apps/files/x"), "/cloud/");
        assert_eq!(to("/"), "/cloud/");
        assert_eq!(to("/index.php/f/12"), "/cloud/files?fileid=12");
        assert_eq!(Redirect::of("/index.php/f/x"), None);
        assert_eq!(Redirect::of("/index.php/login/v2"), None);
    }
}
