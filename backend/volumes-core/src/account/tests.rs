use super::Account;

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
        .mount_options()
        .ends_with("X-mount.idmap=u:0:991:1 g:0:990:1 b:1:500000:65536"));
    for bad in ["mesh", "mesh:many", "nobody:1"] {
        assert!(Account::all(bad, users).is_err(), "{bad}");
    }
}

#[test]
fn an_account_only_names_its_own_volumes() {
    let mesh = Account {
        name: "mesh".into(),
        user: 1,
        group: 1,
        first_sub_id: 1,
    };
    assert_eq!(mesh.volume("my.db").expect("a name"), "mesh.my.db");
    assert_eq!(mesh.own("mesh.my.db"), Some("my.db"));
    assert_eq!(mesh.own("meshes.db"), None);
    assert!(mesh.volume("../db").is_err());
    assert!(mesh.volume(&"a".repeat(129)).is_err());
}
