//! The rules `backend/sections.json` writes down, read from the real file.

use alloc::string::ToString;
use alloc::vec;

use crate::group::Group;
use crate::person::Person;
use crate::sections::SectionTable;

fn table() -> SectionTable {
    SectionTable::parse(include_str!("../../../sections.json")).expect("the table parses")
}

fn person(groups: &[&str]) -> Person {
    Person::build()
        .name("eva".into())
        .display_name("Eva".into())
        .groups(groups.iter().map(ToString::to_string).collect())
        .done()
}

#[test]
fn every_section_named_by_a_route_is_declared() {
    for (route, s) in table().routes() {
        assert!(
            ["public", "internal", "signed-in", "admin", "edge"].contains(&s.as_str())
                || table().sections().contains(s),
            "{route} is in an undeclared section {s}"
        );
    }
}

#[test]
fn an_unknown_route_is_for_admins_only() {
    assert_eq!(table().section("GET", "/api/brand-new"), "admin");
    assert!(!table().allows(&person(&["losos-storage"]), "GET", "admin"));
    assert!(table().allows(&person(&[Group::Admins.name()]), "POST", "admin"));
}

#[test]
fn a_section_group_opens_its_section_and_no_other() {
    let p = person(&["losos-backup"]);
    assert!(table().allows(&p, "POST", table().section("POST", "/api/backup/run")));
    assert!(!table().allows(&p, "POST", table().section("POST", "/api/apps/compose")));
    assert!(!table().allows(&p, "POST", table().section("POST", "/api/backup/restore")));
    assert!(!table().allows(&p, "GET", table().section("GET", "/api/recovery")));
    assert_eq!(table().usable(&p), vec!["backup"]);
}

#[test]
fn viewers_read_every_section_and_change_nothing() {
    let p = person(&["losos-viewers"]);
    assert!(table().allows(&p, "GET", table().section("GET", "/api/storage")));
    assert!(!table().allows(&p, "POST", table().section("POST", "/api/grow")));
    assert!(!table().allows(&p, "GET", table().section("GET", "/api/recovery")));
    assert_eq!(
        table().usable(&p).len(),
        table().sections().len() - table().private().len()
    );
}

#[test]
fn a_managing_edge_reaches_the_apps_and_nothing_admin() {
    assert!(table().edge_allows("GET", table().section("GET", "/api/apps")));
    assert!(table().edge_allows("POST", table().section("POST", "/api/apps/compose")));
    assert!(table().edge_allows("GET", table().section("GET", "/api/status")));
    assert!(!table().edge_allows("POST", table().section("POST", "/api/set-password")));
    assert!(!table().edge_allows("POST", table().section("POST", "/api/edge/path")));
    assert!(!table().edge_allows("GET", table().section("GET", "/api/recovery")));
    assert!(!table().edge_allows("POST", table().section("POST", "/api/people")));
    assert!(!table().edge_allows("POST", table().section("POST", "/api/backup/run")));
    let table = table();
    let managed = table.section("POST", "/api/people/managed");
    assert!(table.edge_allows("POST", managed));
    assert!(!table.allows(&person(&["losos-admins"]), "POST", managed));
    for s in table.edge() {
        assert!(
            table.sections().contains(s),
            "edge section {s} is not declared"
        );
    }
}

#[test]
fn viewers_do_not_read_the_moderation_queue() {
    let p = person(&["losos-viewers"]);
    assert!(!table().allows(&p, "GET", table().section("GET", "/api/moderation")));
    assert!(table().allows(
        &person(&["losos-moderation"]),
        "GET",
        table().section("GET", "/api/moderation")
    ));
    assert!(!table().usable(&p).contains(&"moderation"));
}

#[test]
fn guests_read_and_change_only_what_the_table_lets_them() {
    let at = |m: &str, r: &str| table().guest_allows(m, r, table().section(m, r));
    assert!(at("GET", "/api/ci/runs"));
    assert!(at("POST", "/api/mail/send"));
    assert!(at("POST", "/api/reports"));
    assert!(!at("POST", "/api/ci/dispatch"));
    assert!(!at("POST", "/api/ci/runs/{id}/rerun"));
    // A named section is its group's business, not this rule's.
    assert!(at("POST", "/api/account/profile"));
}

#[test]
fn every_route_the_lists_name_is_served_and_signed_in_or_account() {
    for r in table().guests().iter().chain(table().speech()) {
        let (m, p) = r.split_once(' ').unwrap();
        assert!(
            matches!(table().section(m, p), "signed-in" | "account"),
            "{r} is in {}",
            table().section(m, p)
        );
        assert!(table().routes().contains_key(r), "{r} is not in routes");
    }
    assert!(table().is_speech("POST", "/api/mail/send"));
    assert!(!table().is_speech("POST", "/api/reports"));
    for s in table().private() {
        assert!(
            table().sections().contains(s),
            "private section {s} is not declared"
        );
    }
}

#[test]
fn anyone_signed_in_sees_the_overview_and_changes_their_password() {
    let p = person(&[]);
    assert!(table().allows(&p, "GET", table().section("GET", "/api/state")));
    assert!(table().allows(&p, "POST", table().section("POST", "/api/set-password")));
    assert_eq!(table().usable(&p), [] as [&str; 0]);
}
