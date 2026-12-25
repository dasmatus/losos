//! The shares over real folders, from a password seen to the files written.

mod share_lifecycle;
mod share_revoked;

use std::path::Path;

use super::*;
use crate::people::{LOCKED, TWO_FACTOR};

struct Box_ {
    _dir: assert_fs::TempDir,
    w: Windows,
    root: PathBuf,
}

fn setup() -> Box_ {
    let dir = assert_fs::TempDir::new().unwrap();
    let root = dir.path().to_path_buf();
    std::fs::create_dir_all(root.join("cloud")).unwrap();
    let w = Windows::new(
        root.join("windows"),
        root.join("userdb"),
        root.join("cloud"),
        None,
    );
    Box_ { _dir: dir, w, root }
}

fn account(name: &str, hash: &str, groups: &[&str]) -> Account {
    Account::build()
        .name(name.into())
        .display_name(name.to_uppercase())
        .groups(groups.iter().map(ToString::to_string).collect())
        .disabled(false)
        .hash(hash.into())
        .done()
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn a_learned_password_opens_the_persons_cloud_files() {
    let b = setup();
    let matus = account("matus", "$argon-1", &[OWNER, "losos-admins"]);
    let eva = account("eva", "$argon-2", &[]);
    let all = [matus.clone(), eva.clone()];
    assert!(!b.w.status(&matus).ready());
    let password = String::from_utf8(vec![b'p', b'a', b's', b's', b'w', b'o', b'r', b'd']).unwrap();
    b.w.learn(&matus, &Secret::new(&password), &all);
    assert!(b.w.status(&matus).ready());
    assert!(!b.w.status(&eva).ready());

    let nt = losos_windows_core::NtHash::of(&password).hex();
    assert_eq!(nt, "8846F7EAEE8FB117AD06BDD830B7586C");
    let passwd = read(b.root.join("windows/smbpasswd"));
    assert!(
        passwd.starts_with("losos-win-matus:") && passwd.contains(&format!(":{nt}:[U          ]:")),
        "the owner's smbpasswd line"
    );
    assert_eq!(passwd.lines().count(), 1);
    assert_eq!(
        read(b.root.join("windows/users.map")),
        "losos-win-matus = matus\n"
    );
    let shares = read(b.root.join("windows/shares.conf"));
    // The owner's files are the `notshared` account's.
    let path = b.root.join("cloud/notshared/files");
    assert!(shares.contains("[matus]"), "{shares}");
    assert!(
        shares.contains(&format!("path = {}", path.display())),
        "{shares}"
    );
    assert!(
        shares.contains("valid users = +losos-win-matus"),
        "{shares}"
    );
    assert!(shares.trim_end().ends_with("[global]"), "{shares}");
    assert!(path.is_dir(), "the files folder is made for a first-timer");
    let record: serde_json::Value =
        serde_json::from_str(&read(b.root.join("userdb/losos-win-matus.user"))).unwrap();
    assert_eq!(record["userName"], "losos-win-matus");
    assert_eq!(record["locked"], true);
    let by_uid = b.root.join(format!("userdb/{}.user", record["uid"]));
    assert_eq!(
        std::fs::read_link(by_uid).unwrap(),
        Path::new("losos-win-matus.user")
    );
    // A group of its own, under the same number, for the share to name.
    let group: serde_json::Value =
        serde_json::from_str(&read(b.root.join("userdb/losos-win-matus.group"))).unwrap();
    assert_eq!(group["groupName"], "losos-win-matus");
    assert_eq!(group["gid"], record["gid"]);
    assert_eq!(record["gid"], record["uid"]);
    assert_eq!(
        std::fs::read_link(b.root.join(format!("userdb/{}.group", group["gid"]))).unwrap(),
        Path::new("losos-win-matus.group")
    );

    // Everyone else's share is under their own login.
    let another = String::from_utf8(vec![b'a', b'n', b'o', b't', b'h', b'e', b'r']).unwrap();
    b.w.learn(&eva, &Secret::new(&another), &all);
    assert!(read(b.root.join("windows/shares.conf")).contains(&format!(
        "path = {}",
        b.root.join("cloud/eva/files").display()
    )));
    let passwd = read(b.root.join("windows/smbpasswd"));
    assert_eq!(passwd.lines().count(), 2);
    // One uid each, and neither is the cloud's, which owns the files.
    let cloud_uid = std::fs::metadata(b.root.join("cloud")).unwrap().uid();
    let uids: Vec<u32> = passwd
        .lines()
        .map(|l| l.split(':').nth(1).unwrap().parse().unwrap())
        .collect();
    assert!(uids[0] != uids[1] && !uids.contains(&cloud_uid));
}
