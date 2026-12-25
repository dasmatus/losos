use alloc::format;
use alloc::vec;

use super::*;
use crate::{Groups, Learned, Records};

#[test]
fn samba_and_systemd_read_these_bytes() {
    let account = Account::build()
        .name("homes".into())
        .display_name("Ada".into())
        .groups(vec!["owner".into()])
        .disabled(false)
        .hash("$argon".into())
        .done();
    let mut learned = Learned::default();
    assert!(learned.learn(&account, "password"));
    let everyone = [account];
    let groups = Groups::new("owner", &["mark"]);
    let ready = Ready::among(&everyone, &learned, groups);
    let samba = Samba::of(&ready, 0x1234, |person| {
        format!("/cloud/{}/files", person.login())
    });
    assert_eq!(
        samba.passwd,
        "losos-win-homes:59000:XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX:8846F7EAEE8FB117AD06BDD830B7586C:[U          ]:LCT-00001234:\n"
    );
    assert_eq!(samba.users, "losos-win-homes = homes\n");
    assert_eq!(
        samba.shares,
        "# Written by lososd (backend/src/windows.rs) from the people file.\n\n[homes-files]\n  comment = LosOS Cloud\n  path = /cloud/notshared/files\n  valid users = +losos-win-homes\n  read only = no\n  server smb encrypt = desired\n  force user = losos-cloud\n  force group = losos-cloud\n  create mask = 0600\n  force create mode = 0600\n  directory mask = 0700\n  force directory mode = 0700\n  follow symlinks = no\n  wide links = no\n\n[global]\n"
    );
    let records = Records::of(&ready[0]).unwrap();
    assert_eq!(
        records.files()[0].1,
        br#"{"userName":"losos-win-homes","uid":59000,"gid":59000,"realName":"Ada","homeDirectory":"/var/empty","shell":"/run/current-system/sw/bin/nologin","disposition":"regular","locked":true}"#
    );
    assert_eq!(
        records.files()[1].1,
        br#"{"groupName":"losos-win-homes","gid":59000}"#
    );
}
