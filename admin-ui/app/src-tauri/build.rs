fn main() {
    // The one command a box's page may call, once src/frame.rs admits it.
    let bridge = tauri_build::InlinedPlugin::new()
        .commands(&["act"])
        .default_permission(tauri_build::DefaultPermissionRule::AllowAllCommands);
    let attributes = tauri_build::Attributes::new().plugin("losos-bridge", bridge);
    if let Err(error) = tauri_build::try_build(attributes) {
        panic!("{error:#}");
    }
}
