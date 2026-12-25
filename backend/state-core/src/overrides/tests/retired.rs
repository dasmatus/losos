use super::*;

#[test]
fn retired_lines_are_dropped_and_nothing_else() {
    let old = "{ ... }:\n{\n  losos.keyring.enable = true;\n  losos.hostName = \"box2\";\n  losos.aio.apachePort = 1;\n  losos.aio.https = false; losos.gpu.enable = false;\n  # losos.keyring.enable is gone\n}\n";
    let new = Overrides(old).without_retired();
    assert_eq!(
        new,
        "{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.aio.https = false; losos.gpu.enable = false;\n  # losos.keyring.enable is gone\n}\n"
    );
    assert!(Retired::holds("aio.apachePort"));
    assert!(Retired::holds("tag.opencodeBin") && Retired::holds("hardening.apparmor"));
    assert!(Retired::holds("tag.spilloverStart"));
    assert!(!["cloud.trashDays", "hardening.nosmt", "tag.model"]
        .into_iter()
        .any(Retired::holds));
    assert!(Retired::holds("edge.gateway.skypilot.port"));
    assert_eq!(
        Overrides(Overrides::shipped()).without_retired(),
        Overrides::shipped()
    );
}

#[test]
fn rathole_settings_are_retired_and_the_tunnel_ones_are_not() {
    let old = "{\n  losos.proxy.bootstrapTokenFile = \"/var/secrets/b\";\n  losos.proxy.noisePublicKeyFile = \"/var/secrets/n.pub\";\n  losos.edgeGateway.tunnelPinFile = \"/var/secrets/p\";\n}\n";
    assert_eq!(
        Overrides(old).without_retired(),
        "{\n  losos.edgeGateway.tunnelPinFile = \"/var/secrets/p\";\n}\n"
    );
    assert!(Retired::holds("proxy.rathole.package"));
    assert!(!Retired::holds("proxy.edgeTunnelEndpoint"));
    assert!(!Retired::holds("edgeGateway.tunnelEndpoint"));
}

#[test]
fn the_number_of_t3_code_machines_is_retired_and_t3_code_is_not() {
    let old = "{\n  losos.t3code.enable = true;\n  losos.t3code.machines = 3;\n}\n";
    assert_eq!(
        Overrides(old).without_retired(),
        "{\n  losos.t3code.enable = true;\n}\n"
    );
    assert!(Retired::holds("t3code.machines"));
    assert!(!Retired::holds("t3code.enable"));
}
