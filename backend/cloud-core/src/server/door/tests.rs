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
