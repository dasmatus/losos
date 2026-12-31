use super::Script;

#[test]
fn the_installer_finds_its_lease_on_the_command_line() {
    let line = "init=/nix/store/x/init losos.lease=http://192.168.1.2:8443/l quiet\n";
    assert_eq!(Script::lease_in(line), Some("http://192.168.1.2:8443/l"));
    assert_eq!(
        Script::lease_in("quiet losos.lease=file:///etc/shadow"),
        None
    );
}
