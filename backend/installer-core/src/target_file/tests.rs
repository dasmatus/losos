use super::{Firmware, TangServer, TargetFile};
use alloc::string::String;
use alloc::vec;

fn render(drives: &[&str], tpm: bool, firmware: Firmware, keys: &[&str]) -> String {
    TargetFile {
        drives: &drives
            .iter()
            .map(|drive| String::from(*drive))
            .collect::<vec::Vec<_>>(),
        tpm,
        tang: vec![],
        firmware,
        gpg_keys: &keys
            .iter()
            .map(|key| String::from(*key))
            .collect::<vec::Vec<_>>(),
        mesh_keys: &[],
    }
    .render()
}

#[test]
fn the_file_is_exact() {
    let drives = [String::from("/dev/vdb"), String::from("/dev/vdc")];
    let keys = [String::from("KEY  \n\nEND\n")];
    let file = TargetFile {
        drives: &drives,
        tpm: true,
        tang: vec![
            TangServer {
                url: "http://tang.lan",
                thumbprint: "abc",
                required: false,
            },
            TangServer {
                url: "https://edge.test",
                thumbprint: "def",
                required: true,
            },
        ],
        firmware: Firmware::Bios,
        gpg_keys: &keys,
        mesh_keys: &[],
    };
    let text = file.render();
    let (preamble, body) = text.split_once("{ ... }:\n").unwrap();
    assert!(preamble.lines().all(|line| line.starts_with("# ")));
    assert_eq!(preamble.lines().count(), 7);
    assert_eq!(
        body,
        r#"
{
  losos.targetDrives = [ "/dev/vdb" "/dev/vdc" ];
  losos.tpm.enable = true;
  losos.tpm.tang = [
    { url = "http://tang.lan"; thumbprint = "abc"; }
    { url = "https://edge.test"; thumbprint = "def"; edge = true; }
  ];
  losos.bios = true;
  # Seeded for the losos terminal client; see docs/terminal-access.md.
  losos.access.gpgKeys = [
    ''
      KEY
      
      END
    ''
  ];
}
"#
    );
}

#[test]
fn a_stock_file_says_nothing_about_tang_or_keys() {
    let text = render(&["/dev/vdb"], false, Firmware::Uefi, &[]);
    assert!(text.ends_with(
        "\n{\n  losos.targetDrives = [ \"/dev/vdb\" ];\n  losos.tpm.enable = false;\n  losos.bios = false;\n}\n"
    ));
    assert!(!text.contains("tang") && !text.contains("gpgKeys"));
}

#[test]
fn seeded_keys_go_in_as_indented_strings() {
    let key = "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\nmDMEZ\n=abcd\n-----END PGP PUBLIC KEY BLOCK-----\n";
    let text = render(&["/dev/vdb"], true, Firmware::Uefi, &[key]);
    assert!(text.contains(
        "  losos.access.gpgKeys = [\n    ''\n      -----BEGIN PGP PUBLIC KEY BLOCK-----\n"
    ));
    assert!(text.contains("      -----END PGP PUBLIC KEY BLOCK-----\n    ''\n  ];\n}\n"));
}
