//! The name a box joins the mesh under.

use crate::{MeshName, MeshNotReady};

#[test]
fn the_mesh_join_needs_a_name_of_its_own() {
    let body = |lines: &str| format!("{{ ... }}:\n{{\n{lines}}}\n");
    // Not joining: nothing to check, stock name and all.
    assert_eq!(
        MeshName::check(&body("  losos.cluster.enable = false;\n")),
        Ok(())
    );
    // Joining without a name of its own is refused.
    assert_eq!(
        MeshName::check(&body("  losos.cluster.enable = true;\n")),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(&body(
            "  losos.hostName = \"mattbox\";\n  losos.cluster.enable = true;\n"
        )),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(&body(
            "  losos.hostName = \"losos\";\n  losos.cluster.enable = true;\n"
        )),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(&body(
            "  losos.hostName = \"kitchen\";\n  losos.cluster.enable = true;\n"
        )),
        Ok(())
    );
    // The appliance id and the node name come before the host name,
    // as in modules/options.nix.
    assert_eq!(
        MeshName::check(&body(
            "  losos.cluster.enable = true;\n  losos.edgeGateway.applianceId = \"kitchen\";\n"
        )),
        Ok(())
    );
    assert_eq!(
        MeshName::check(&body(
            "  losos.hostName = \"kitchen\";\n  losos.cluster.enable = true;\n  losos.cluster.nodeName = \"\";\n"
        )),
        Err(MeshNotReady::StockName)
    );
}
