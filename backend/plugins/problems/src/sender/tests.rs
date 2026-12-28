use super::*;
use crate::found::Found;
use crate::model::FAILURE_RESULT;
use serde_json::json;

struct Entry;

impl Entry {
    /// A failure of nginx, with the fields journald adds for its sender.
    fn failure(unit_field: &str, sender: &Value) -> Value {
        let mut entry = json!({ "MESSAGE_ID": FAILURE_RESULT, "UNIT_RESULT": "exit-code" });
        entry[unit_field] = json!("nginx.service");
        for (name, value) in sender.as_object().into_iter().flatten() {
            entry[name] = value.clone();
        }
        entry
    }

    fn is_counted(entry: Value) -> bool {
        !Found::among(&[entry]).without(None).is_empty()
    }
}

#[test]
fn only_the_box_manager_reports_on_its_services() {
    let system = json!({ "_PID": "1", "_UID": "0", "_TRANSPORT": "journal" });
    assert!(Entry::is_counted(Entry::failure("UNIT", &system)));
    let service = json!({
        "_PID": "4242", "_UID": "1000", "_TRANSPORT": "journal", "_COMM": "systemd",
        "_SYSTEMD_UNIT": "eva-sync.service",
    });
    assert!(!Entry::is_counted(Entry::failure("UNIT", &service)));
    assert!(!Entry::is_counted(Entry::failure("USER_UNIT", &service)));
    assert!(!Entry::is_counted(Entry::failure("UNIT", &json!({}))));
    // A field a program may set cannot stand in for journald's own.
    let claimed = json!({ "_PID": "4242", "PID": "1", "SYSLOG_PID": "1" });
    assert!(!Entry::is_counted(Entry::failure("UNIT", &claimed)));
}

#[test]
fn a_person_manager_reports_on_its_own_units_alone() {
    let manager = |uid: &str, user_unit: &str| {
        json!({
            "_PID": "990", "_UID": uid, "_TRANSPORT": "journal",
            "_SYSTEMD_UNIT": "user@1000.service", "_SYSTEMD_USER_UNIT": user_unit,
        })
    };
    let own = manager("1000", "init.scope");
    assert!(Entry::is_counted(Entry::failure("USER_UNIT", &own)));
    assert!(!Entry::is_counted(Entry::failure("UNIT", &own)));
    let app = manager("1000", "app.service");
    assert!(!Entry::is_counted(Entry::failure("USER_UNIT", &app)));
    let other = manager("1001", "init.scope");
    assert!(!Entry::is_counted(Entry::failure("USER_UNIT", &other)));
}
