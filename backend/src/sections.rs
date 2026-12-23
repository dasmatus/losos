//! Who may call which route: `backend/sections.json`, compiled in.
//!
//! The admin pages are split into sections (storage, backup, apps, ...),
//! and each section is a LosOS Login group, `losos-<section>`. A route
//! belongs to one section, or is `public` (no sign-in at all, and never reaches
//! [`crate::http`]'s guard), `internal` (asked by nginx alone, for its own
//! decisions, and never proxied to a client), `signed-in` (anyone with an account) or
//! `admin`. `losos-admins` may do everything, `losos-viewers` may read every
//! named section, and a route the table does not name is `admin`, so a new
//! route is closed until someone puts it in a section.
//!
//! `modules/identity.nix` reads the same file for the public routes nginx
//! lets through without asking LosOS Login, so the two cannot disagree.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::people::Person;

const TABLE: &str = include_str!("../sections.json");

#[derive(Debug, Deserialize)]
struct Table {
    viewers: String,
    sections: Vec<String>,
    /// Sections `losos-viewers` do not read: reports and who is muted.
    private: Vec<String>,
    /// The `signed-in` routes that change something and that a guest may
    /// still call (`crate::roles`).
    guests: Vec<String>,
    /// The routes a muted person may not call (`crate::moderation`).
    speech: Vec<String>,
    edge: Vec<String>,
    routes: BTreeMap<String, String>,
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(TABLE).expect("backend/sections.json parses"))
}

/// The section a route is in: `public`, `signed-in`, `admin` or a name.
pub fn section(method: &str, pattern: &str) -> &'static str {
    table()
        .routes
        .get(&format!("{} {pattern}", method.to_ascii_uppercase()))
        .map_or("admin", String::as_str)
}

/// Whether `person` may call `method` on a route in `section`.
pub(crate) fn allows(person: &Person, method: &str, section: &str) -> bool {
    if person.is_admin() {
        return true;
    }
    match section {
        "public" | "signed-in" => true,
        "admin" | "internal" => false,
        named => {
            let group = format!("losos-{named}");
            person.groups.contains(&group)
                || (method.eq_ignore_ascii_case("GET")
                    && !table().private.iter().any(|p| p == named)
                    && person.groups.iter().any(|g| *g == table().viewers))
        }
    }
}

/// Whether a guest (`crate::roles::GUESTS`) may call `method` on
/// `pattern`, a route in `section`: reading anything signed in, and of what
/// changes something only the few routes the table's `guests` list names.
/// Named sections stay as their groups say.
pub(crate) fn guest_allows(method: &str, pattern: &str, section: &str) -> bool {
    section != "signed-in"
        || method.eq_ignore_ascii_case("GET")
        || table()
            .guests
            .contains(&format!("{} {pattern}", method.to_ascii_uppercase()))
}

/// Whether `method` on `pattern` is speaking: sending mail, changing what
/// others see on a profile. A muted person may not.
pub(crate) fn speech(method: &str, pattern: &str) -> bool {
    table()
        .speech
        .contains(&format!("{} {pattern}", method.to_ascii_uppercase()))
}

/// Whether a company edge the owner let manage this box may call `method`
/// on a route in `section`: the sections in the table's `edge` list, and
/// reading what anyone signed in may read. Never an `admin` route, so the
/// edge cannot let itself in further, read the recovery code or add people.
pub(crate) fn edge_allows(method: &str, section: &str) -> bool {
    match section {
        "public" => true,
        "signed-in" => method.eq_ignore_ascii_case("GET"),
        "admin" => false,
        named => table().edge.iter().any(|s| s == named),
    }
}

/// Every named section, in the table's order: the parts of the box a person
/// can be given one by one on the Users pane.
pub fn names() -> Vec<&'static str> {
    table().sections.iter().map(String::as_str).collect()
}

/// The named sections `person` can use, for `GET /api/me`: the admin UI
/// shows the panes these open and hides the rest.
pub fn usable(person: &Person) -> Vec<&'static str> {
    table()
        .sections
        .iter()
        .map(String::as_str)
        .filter(|s| allows(person, "GET", s))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::ADMINS;

    fn person(groups: &[&str]) -> Person {
        Person {
            name: "eva".into(),
            display_name: "Eva".into(),
            groups: groups.iter().map(ToString::to_string).collect(),
        }
    }

    #[test]
    fn every_route_lososd_serves_is_in_the_table_and_nothing_else_is() {
        // http.rs and every route module split out of it under src/http/.
        let mut source = include_str!("http.rs").to_string();
        let mut dirs = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/http")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    source.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        let mut served = std::collections::BTreeSet::new();
        // `.route("/api/x", web::get()...` across line breaks.
        let flat: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
        for piece in flat.split(".route(").skip(1) {
            let Some(rest) = piece.trim_start().strip_prefix('"') else {
                continue;
            };
            let Some((path, after)) = rest.split_once('"') else {
                continue;
            };
            let Some(method) = after
                .trim_start_matches([',', ' '])
                .strip_prefix("web::")
                .and_then(|m| m.split_once('('))
                .map(|(m, _)| m.to_ascii_uppercase())
            else {
                continue;
            };
            served.insert(format!("{method} {path}"));
        }
        // `web::resource("/api/x")...route(web::post()...` for a route with
        // its own limits, up to the next plain `.route("`.
        for piece in flat.split("web::resource(").skip(1) {
            let Some((path, after)) = piece
                .trim_start()
                .strip_prefix('"')
                .and_then(|rest| rest.split_once('"'))
            else {
                continue;
            };
            let own = after.split(".route(\"").next().unwrap_or("");
            for m in own.split(".route(web::").skip(1) {
                if let Some((method, _)) = m.split_once('(') {
                    served.insert(format!("{} {path}", method.to_ascii_uppercase()));
                }
            }
        }
        // And every route a shipped plugin's manifest declares. The probe
        // is a test plugin that never ships; its routes are admin only.
        let plugins = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins");
        for entry in std::fs::read_dir(&plugins).unwrap().flatten() {
            let manifest = entry.path().join("manifest.json");
            if entry.file_name() == "probe" || !manifest.exists() {
                continue;
            }
            let doc: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
            for r in doc["routes"].as_array().into_iter().flatten() {
                served.insert(format!(
                    "{} {}",
                    r["method"].as_str().unwrap(),
                    r["path"].as_str().unwrap()
                ));
            }
        }
        assert!(served.len() > 50, "found only {served:?}");
        let listed: std::collections::BTreeSet<String> = table().routes.keys().cloned().collect();
        let missing: Vec<_> = served.difference(&listed).collect();
        let stale: Vec<_> = listed.difference(&served).collect();
        assert!(missing.is_empty(), "routes with no section: {missing:?}");
        assert!(
            stale.is_empty(),
            "sections.json names routes nobody serves: {stale:?}"
        );
    }

    #[test]
    fn every_section_named_by_a_route_is_declared() {
        for (route, s) in &table().routes {
            assert!(
                ["public", "internal", "signed-in", "admin"].contains(&s.as_str())
                    || table().sections.contains(s),
                "{route} is in an undeclared section {s}"
            );
        }
    }

    #[test]
    fn an_unknown_route_is_for_admins_only() {
        assert_eq!(section("GET", "/api/brand-new"), "admin");
        assert!(!allows(&person(&["losos-storage"]), "GET", "admin"));
        assert!(allows(&person(&[ADMINS]), "POST", "admin"));
    }

    #[test]
    fn a_section_group_opens_its_section_and_no_other() {
        let p = person(&["losos-backup"]);
        assert!(allows(&p, "POST", section("POST", "/api/backup/run")));
        assert!(!allows(&p, "POST", section("POST", "/api/apps/compose")));
        assert!(!allows(&p, "POST", section("POST", "/api/backup/restore")));
        assert!(!allows(&p, "GET", section("GET", "/api/recovery")));
        assert_eq!(usable(&p), vec!["backup"]);
    }

    #[test]
    fn viewers_read_every_section_and_change_nothing() {
        let p = person(&["losos-viewers"]);
        assert!(allows(&p, "GET", section("GET", "/api/storage")));
        assert!(!allows(&p, "POST", section("POST", "/api/grow")));
        assert!(!allows(&p, "GET", section("GET", "/api/recovery")));
        assert_eq!(
            usable(&p).len(),
            table().sections.len() - table().private.len()
        );
    }

    #[test]
    fn a_managing_edge_reaches_the_apps_and_nothing_admin() {
        assert!(edge_allows("GET", section("GET", "/api/apps")));
        assert!(edge_allows("POST", section("POST", "/api/apps/compose")));
        assert!(edge_allows("GET", section("GET", "/api/status")));
        assert!(!edge_allows("POST", section("POST", "/api/set-password")));
        assert!(!edge_allows("POST", section("POST", "/api/edge/manage")));
        assert!(!edge_allows("GET", section("GET", "/api/recovery")));
        assert!(!edge_allows("POST", section("POST", "/api/people")));
        assert!(!edge_allows("POST", section("POST", "/api/backup/run")));
        for s in &table().edge {
            assert!(
                table().sections.contains(s),
                "edge section {s} is not declared"
            );
        }
    }

    #[test]
    fn viewers_do_not_read_the_moderation_queue() {
        let p = person(&["losos-viewers"]);
        assert!(!allows(&p, "GET", section("GET", "/api/moderation")));
        assert!(allows(
            &person(&["losos-moderation"]),
            "GET",
            section("GET", "/api/moderation")
        ));
        assert!(!usable(&p).contains(&"moderation"));
    }

    #[test]
    fn guests_read_and_change_only_what_the_table_lets_them() {
        let at = |m: &str, r: &str| guest_allows(m, r, section(m, r));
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
        for r in table().guests.iter().chain(&table().speech) {
            let (m, p) = r.split_once(' ').unwrap();
            assert!(
                matches!(section(m, p), "signed-in" | "account"),
                "{r} is in {}",
                section(m, p)
            );
            assert!(table().routes.contains_key(r), "{r} is not in routes");
        }
        assert!(speech("POST", "/api/mail/send"));
        assert!(!speech("POST", "/api/reports"));
        for s in &table().private {
            assert!(
                table().sections.contains(s),
                "private section {s} is not declared"
            );
        }
    }

    #[test]
    fn anyone_signed_in_sees_the_overview_and_changes_their_password() {
        let p = person(&[]);
        assert!(allows(&p, "GET", section("GET", "/api/state")));
        assert!(allows(&p, "POST", section("POST", "/api/set-password")));
        assert_eq!(usable(&p), [] as [&str; 0]);
    }
}
