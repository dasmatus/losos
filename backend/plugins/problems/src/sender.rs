//! Who wrote a journal entry. Any program may send the journal the fields
//! systemd describes a failure with, so an entry counts only when the fields
//! journald adds itself (the ones that begin with `_`) name a manager.

use alloc::format;
use serde_json::Value;

/// A systemd that reports on units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sender {
    /// PID 1, which speaks for the box's services (`UNIT`).
    System,
    /// A person's own manager, which speaks for theirs (`USER_UNIT`).
    Person,
}

impl Sender {
    /// The manager that wrote `entry`, or `None` for any other program.
    #[must_use]
    pub fn of(entry: &Value) -> Option<Self> {
        let field = |name: &str| entry[name].as_str().unwrap_or_default();
        if field("_PID") == "1" {
            return Some(Self::System);
        }
        let own_manager = format!("user@{}.service", field("_UID"));
        (field("_SYSTEMD_UNIT") == own_manager && field("_SYSTEMD_USER_UNIT") == "init.scope")
            .then_some(Self::Person)
    }

    /// Whether `entry` may name a problem: a line of the kernel's, or one a
    /// manager wrote about a unit that is its own.
    #[must_use]
    pub fn vouches(entry: &Value) -> bool {
        if entry["_TRANSPORT"] == "kernel" {
            return true;
        }
        match Self::of(entry) {
            Some(Self::System) => true,
            Some(Self::Person) => entry["UNIT"].is_null() && !entry["USER_UNIT"].is_null(),
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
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
}
