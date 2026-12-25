use super::MeshNote;
use alloc::string::ToString;

#[test]
fn every_line_says_who_and_what() {
    for (note, line) in [
        (
            MeshNote::Reading("git://m"),
            "autoprovision: reading the mesh's configuration from git://m",
        ),
        (
            MeshNote::Signed {
                signer: "attic",
                key: "ed25519:k",
            },
            "autoprovision: the mesh's configuration is signed by attic (ed25519:k)",
        ),
        (
            MeshNote::Laid("modules/overrides.nix"),
            "autoprovision: modules/overrides.nix becomes this box's own",
        ),
        (
            MeshNote::Recorded {
                name: "attic",
                folder: "boxes",
            },
            "autoprovision: attic is on the mirror under boxes/",
        ),
        (
            MeshNote::NotRecorded("offline"),
            "autoprovision: warning: the box did not register on the mirror (offline); the running box's mesh sync shows it later",
        ),
    ] {
        assert_eq!(note.to_string(), line);
    }
}
