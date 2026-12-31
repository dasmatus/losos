use super::Own;

#[test]
fn a_new_box_gets_the_settings_and_not_the_identity() {
    let text = "{ ... }:\n\n{\n  losos.hostName = \"brisk-losos\";\n  losos.autoprovision.enable = true;\n  losos.autoprovision.box = \"attic\";\n  losos.edgeGateway.applianceId = \"attic\";\n  losos.cloud.enable = false;\n}\n";
    let shared = Own::leave_out(text);
    assert!(
        !shared.contains("attic") && !shared.contains("brisk"),
        "{shared}"
    );
    assert!(shared.contains("losos.autoprovision.enable = true;"));
    assert!(shared.contains("losos.cloud.enable = false;"));
    assert!(shared.starts_with("{ ... }:") && shared.ends_with("}\n"));
}
