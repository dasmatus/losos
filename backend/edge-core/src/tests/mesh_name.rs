//! The name a box joins the mesh under.

use crate::{MeshName, MeshNotReady};
use alloc::format;
use alloc::string::String;

fn body(lines: &str) -> String {
    format!("{{ ... }}:\n{{\n{lines}}}\n")
}

#[test]
fn the_mesh_join_needs_a_name_of_its_own() {
    // Not joining: nothing to check, stock name and all.
    assert_eq!(
        MeshName::check("", &body("  losos.cluster.enable = false;\n")),
        Ok(())
    );
    // Joining without a name of its own is refused.
    assert_eq!(
        MeshName::check("", &body("  losos.cluster.enable = true;\n")),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(
            "",
            &body("  losos.hostName = \"mattbox\";\n  losos.cluster.enable = true;\n")
        ),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(
            "",
            &body("  losos.hostName = \"losos\";\n  losos.cluster.enable = true;\n")
        ),
        Err(MeshNotReady::StockName)
    );
    assert_eq!(
        MeshName::check(
            "",
            &body("  losos.hostName = \"kitchen\";\n  losos.cluster.enable = true;\n")
        ),
        Ok(())
    );
    // The appliance id and the node name come before the host name,
    // as in modules/options.nix.
    assert_eq!(
        MeshName::check(
            "",
            &body(
                "  losos.cluster.enable = true;\n  losos.edgeGateway.applianceId = \"kitchen\";\n"
            )
        ),
        Ok(())
    );
    assert_eq!(
        MeshName::check("", &body(
            "  losos.hostName = \"kitchen\";\n  losos.cluster.enable = true;\n  losos.cluster.nodeName = \"\";\n"
        )),
        Err(MeshNotReady::StockName)
    );
}

#[test]
fn a_box_that_starts_sharing_with_its_network_needs_a_name() {
    let stock = body("  losos.sharingLocally = true;\n");
    let named = body("  losos.hostName = \"kitchen\";\n  losos.sharingLocally = true;\n");
    assert_eq!(MeshName::check("", &stock), Err(MeshNotReady::StockName));
    assert_eq!(MeshName::check("", &named), Ok(()));
    // One that shares already may go on without one.
    assert_eq!(MeshName::check(&stock, &stock), Ok(()));
}
