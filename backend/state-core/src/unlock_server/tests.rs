use super::*;

const THUMBPRINT: &str = "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";
const BODY: &str = "{ ... }:\n{\n  losos.hostName = \"attic\";\n}\n";

fn home() -> UnlockServer {
    UnlockServer::new(" http://192.168.1.1:7500/ ", THUMBPRINT).unwrap()
}

#[test]
fn a_server_is_written_as_one_line_and_read_back() {
    let on = UnlockServer::written(BODY, Some(&home()));
    let line = format!("  losos.tpm.unlockServer = \"http://192.168.1.1:7500#{THUMBPRINT}\";\n");
    assert!(on.contains(&line), "{on}");
    assert!(Overrides::new(&on).check_apply().is_ok(), "{on}");
    assert_eq!(UnlockServer::of(&on), Some(home()));

    let off = UnlockServer::written(&on, None);
    assert!(off.contains("  losos.tpm.unlockServer = null;\n"), "{off}");
    assert_eq!(UnlockServer::of(&off), None);
    assert!(off.contains("losos.hostName = \"attic\";"), "{off}");
}

#[test]
fn what_could_leave_the_nix_string_is_refused() {
    let urls = [
        "",
        "http://",
        "192.168.1.1:7500",
        "ftp://tang",
        "http://tang lan",
        "http://tang\"; evil = \"",
        "http://${evil}",
        "http://tang#two",
        "http://tang\\",
    ];
    for url in urls {
        assert!(UnlockServer::new(url, THUMBPRINT).is_err(), "{url}");
    }
    for thumbprint in ["", "short", "x3ZDsT7uAzTcJiJ9qZ7f0w\"8Kq0"] {
        assert!(UnlockServer::new("http://tang", thumbprint).is_err());
    }
}

#[test]
fn an_apply_carries_the_server_and_never_changes_it() {
    let on = UnlockServer::written(BODY, Some(&home()));
    let renamed = on.replace("attic", "cellar");
    assert!(UnlockServer::unchanged(&on, &renamed).is_ok());
    assert!(UnlockServer::unchanged(BODY, BODY).is_ok());
    assert!(UnlockServer::unchanged(BODY, &on).is_err());
    assert!(UnlockServer::unchanged(&on, BODY).is_err());
}

#[test]
fn a_restore_keeps_the_boxs_own_server() {
    let on = UnlockServer::written(BODY, Some(&home()));
    assert_eq!(UnlockServer::kept(BODY, BODY), BODY);
    assert_eq!(UnlockServer::of(&UnlockServer::kept(BODY, &on)), None);
    assert_eq!(
        UnlockServer::of(&UnlockServer::kept(&on, BODY)),
        Some(home())
    );
}
