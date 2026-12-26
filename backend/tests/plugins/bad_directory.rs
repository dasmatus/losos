//! A bad plugin directory stops the daemon.

use super::*;

#[test]
fn a_bad_plugin_directory_stops_the_daemon() {
    // A writable package: lososd refuses to start rather than run without.
    let dir = TempDir::new().unwrap();
    let held = HeldPort::new();
    let root = dir.path().join("store");
    let pkg = root.join("0000-losos-plugins");
    std::fs::create_dir_all(&pkg).unwrap();
    let (name, wasm, manifest) = &components()[0];
    std::fs::write(pkg.join(format!("{name}.wasm")), wasm).unwrap();
    std::fs::write(pkg.join(format!("{name}.json")), manifest).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_lososd"))
        .env("LOSOS_NO_DBUS", "1")
        .env("LOSOS_STATE_DIR", dir.path().join("state"))
        .env("LOSOS_ADMIN_TOKEN_FILE", dir.path().join("token"))
        .env("LOSOS_ADMIN_PORT", held.number().to_string())
        .env("LOSOS_PLUGIN_DIR", &pkg)
        .env("LOSOS_PLUGIN_TRUST_ROOT", &root)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("writable"), "{stderr}");

    // And the same files outside the trusted root. On a box without nix
    // (where `/nix/store` does not exist) lososd cannot resolve the store
    // root at all, so the sentence to assert is whichever refusal it hit.
    let out = Command::new(env!("CARGO_BIN_EXE_lososd"))
        .env("LOSOS_NO_DBUS", "1")
        .env("LOSOS_STATE_DIR", dir.path().join("state"))
        .env("LOSOS_ADMIN_TOKEN_FILE", dir.path().join("token"))
        .env("LOSOS_ADMIN_PORT", held.number().to_string())
        .env("LOSOS_PLUGIN_DIR", &pkg)
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("outside") || stderr.contains("resolving /nix/store"),
        "{stderr}"
    );
}
