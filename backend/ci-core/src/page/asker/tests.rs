use std::string::ToString;

use super::{Asker, Denied, RepoInfo, Rights};

impl Asker {
    fn of(name: &'static str, admin: &'static str) -> Asker {
        Asker::read(|header| match header {
            "x-losos-person" => name,
            "x-losos-admin" => admin,
            _ => "",
        })
    }

    fn rights_with(&self, permission: &str) -> (bool, bool) {
        let info = RepoInfo::build()
            .private(true)
            .default_branch("main".to_string())
            .permission(permission.to_string())
            .r#ref("refs/heads/main".to_string())
            .sha(None)
            .done();
        let rights = self.rights(Some(&info));
        (rights.can_read(), rights.can_write())
    }
}

#[test]
fn a_person_has_what_the_repository_gives_them() {
    let eva = Asker::of(" eva ", "0");
    assert!(!eva.admin());
    assert_eq!(eva.account(), "eva");
    assert_eq!(eva.rights_with("none"), (false, false));
    assert_eq!(eva.rights_with("read"), (true, false));
    assert_eq!(eva.rights_with("write"), (true, true));
    assert_eq!(eva.rights_with("admin"), (true, true));
}

#[test]
fn no_answer_allows_nothing() {
    let rights = Asker::of("eva", "").rights(None);
    assert!(!rights.can_read() && !rights.can_write());
}

#[test]
fn an_administrator_needs_no_leave() {
    let admin = Asker::of("", "1");
    assert_eq!(admin.account(), "");
    assert_eq!(admin.rights_with("none"), (true, true));
    assert!(admin.rights(None).can_write());
    assert_eq!(admin.named("the administrator"), "the administrator");
    assert_eq!(Asker::of("eva", "1").named("the administrator"), "eva");
    assert!(!Asker::of("eva", "true").admin());
}

#[test]
fn what_someone_may_not_read_is_not_there() {
    let change = |read, write| {
        let rights = Rights { read, write };
        rights.to_change(Denied::NoRun, Denied::RunReadOnly)
    };
    assert_eq!(change(false, false), Err(Denied::NoRun));
    assert_eq!(change(true, false), Err(Denied::RunReadOnly));
    assert_eq!(change(true, true), Ok(()));
}
