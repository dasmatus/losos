use alloc::vec;

use super::Account;
use crate::record::Record;

fn volume(name: &str, sealed: bool) -> Record {
    Record::build()
        .name(name.into())
        .id("1".into())
        .blocks(1)
        .boxes(vec!["alpha".into()])
        .sealed(sealed)
        .done()
}

fn account(name: &str) -> Account {
    Account {
        name: name.into(),
        user: 1,
        group: 1,
        first_sub_id: 1,
    }
}

#[test]
fn accounts_take_their_ids_from_the_users_of_the_box() {
    let users = "root:x:0:0::/root:/bin/sh\ndocker-mesh:x:991:990::/var/empty:/bin/no\n";
    let all = Account::all("mesh:500000\n", users).expect("an account");
    let [mesh] = all.as_slice() else {
        panic!("{all:?}");
    };
    assert_eq!(
        (mesh.user, mesh.group, mesh.first_sub_id),
        (991, 990, 500_000)
    );
    assert!(mesh
        .mount_options(&volume("mesh.db", false))
        .ends_with("X-mount.idmap=u:0:991:1 g:0:990:1 b:1:500000:65536"));
    for bad in ["mesh", "mesh:many", "nobody:1"] {
        assert!(Account::all(bad, users).is_err(), "{bad}");
    }
}

#[test]
fn an_account_only_names_its_own_volumes() {
    let mesh = account("mesh");
    assert_eq!(mesh.volume("my.db").expect("a name"), "mesh.my.db");
    assert_eq!(mesh.own("mesh.my.db"), Some("my.db"));
    assert_eq!(mesh.own("meshes.db"), None);
    assert!(mesh.volume("../db").is_err());
    assert!(mesh.volume(&"a".repeat(129)).is_err());
}

#[test]
fn a_private_volume_is_never_written_unsealed() {
    let (own, mesh) = (account("notshared"), account("mesh"));
    assert!(own.seals() && !mesh.seals());
    own.trusts(&volume("notshared.db", true), false)
        .expect("sealed");
    own.trusts(&volume("notshared.db", false), true)
        .expect("from an older build");
    assert!(own.trusts(&volume("notshared.db", false), false).is_err());
    // There were none of these before volumes were sealed.
    let lie = volume("notshared.box-1.app-db", false);
    assert!(own.trusts(&lie, true).is_err());
    mesh.trusts(&volume("mesh.db", false), false).expect("mesh");
}

#[test]
fn an_apps_files_keep_the_ids_of_the_box() {
    let own = account("notshared");
    let app = own.mount_options(&volume("notshared.box-1.app-db", true));
    assert!(!app.contains("idmap") && app.contains("noinit_itable"));
    let docker = own.mount_options(&volume("notshared.db", true));
    assert!(docker.contains("idmap") && docker.contains("noinit_itable"));
}
