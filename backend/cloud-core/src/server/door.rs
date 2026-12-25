//! The doors of the cloud: the ones open to anyone, and the ones for
//! people signed in.

use alloc::vec::Vec;

/// What answers without anyone signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Open {
    Status,
    Capabilities,
    /// Login Flow v2: a sign-in starts.
    FlowStart,
    FlowPoll,
    DavOptions,
}

impl Open {
    #[must_use]
    pub fn of(method: &str, path: &str) -> Option<Open> {
        match (method, path) {
            ("GET" | "HEAD", "/status.php") => Some(Open::Status),
            ("GET", "/ocs/v1.php/cloud/capabilities" | "/ocs/v2.php/cloud/capabilities") => {
                Some(Open::Capabilities)
            }
            ("POST", "/index.php/login/v2") => Some(Open::FlowStart),
            ("POST", "/index.php/login/v2/poll") => Some(Open::FlowPoll),
            ("OPTIONS", dav) if dav.starts_with("/remote.php/") => Some(Open::DavOptions),
            _ => None,
        }
    }
}

/// The part of the cloud a signed-in person's request is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Door<'a> {
    Dav,
    /// The calendar app, with the path below it in pieces.
    Calendar(Vec<&'a str>),
    Api,
    Ocs,
    Nowhere,
}

impl<'a> Door<'a> {
    #[must_use]
    pub fn of(path: &'a str) -> Door<'a> {
        if path.starts_with("/remote.php/") {
            return Door::Dav;
        }
        if let Some(rest) = path.strip_prefix("/cloud/api/calendar") {
            if rest.is_empty() || rest.starts_with('/') {
                return Door::Calendar(rest.split('/').filter(|part| !part.is_empty()).collect());
            }
        }
        if path == "/cloud/api" || path.starts_with("/cloud/api/") {
            return Door::Api;
        }
        if path.starts_with("/ocs/") {
            return Door::Ocs;
        }
        Door::Nowhere
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_leads_to_one_door() {
        assert_eq!(Door::of("/remote.php/dav/files/eva"), Door::Dav);
        assert_eq!(Door::of("/cloud/api/calendar"), Door::Calendar(Vec::new()));
        assert_eq!(
            Door::of("/cloud/api/calendar/events//7"),
            Door::Calendar(std::vec!["events", "7"])
        );
        assert_eq!(Door::of("/cloud/api/calendars"), Door::Api);
        assert_eq!(Door::of("/cloud/apis"), Door::Nowhere);
        assert_eq!(Door::of("/ocs/v2.php/x"), Door::Ocs);
    }

    #[test]
    fn only_a_few_calls_are_open_to_anyone() {
        assert_eq!(Open::of("HEAD", "/status.php"), Some(Open::Status));
        assert_eq!(Open::of("POST", "/status.php"), None);
        assert_eq!(
            Open::of("OPTIONS", "/remote.php/dav/"),
            Some(Open::DavOptions)
        );
        assert_eq!(Open::of("GET", "/remote.php/dav/"), None);
        assert_eq!(
            Open::of("POST", "/index.php/login/v2/poll"),
            Some(Open::FlowPoll)
        );
    }
}
