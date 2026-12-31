use super::MeshNote;
use alloc::string::ToString;

#[test]
fn every_line_says_who_and_what() {
    for (note, line) in [
        (
            MeshNote::Asking("http://edge"),
            "autoprovision: asking for the settings at http://edge",
        ),
        (
            MeshNote::Signed {
                signer: "attic",
                key: "ed25519:k",
            },
            "autoprovision: the settings are signed by attic (ed25519:k)",
        ),
        (
            MeshNote::Laid("modules/overrides.nix"),
            "autoprovision: modules/overrides.nix becomes this box's own",
        ),
    ] {
        assert_eq!(note.to_string(), line);
    }
    assert!(MeshNote::Waiting.to_string().contains("New PCs"));
}
