//! The installer once it carries a release key.

use super::{text, Fake};
use rcgen::SigningKey as _;
use std::fs;

struct Maker {
    pair: rcgen::KeyPair,
}

impl Maker {
    fn new() -> Maker {
        Maker {
            pair: rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519).unwrap(),
        }
    }

    /// Sign what `fake` serves as the program's checksum file.
    fn sign(&self, fake: &Fake) {
        let sums = fs::read(fake.served().join(format!("{}.sha256", Fake::name()))).unwrap();
        let signature = self.pair.sign(&sums).unwrap();
        fs::write(
            fake.served().join(format!("{}.sha256.sig", Fake::name())),
            signature,
        )
        .unwrap();
    }
}

#[test]
fn only_a_release_signed_with_the_key_is_installed() {
    let maker = Maker::new();
    let key = format!("A comment.\n{}", maker.pair.public_key_pem());
    let fake = Fake::with_key(&key);
    let installed = fake.dir.path().join("home/.local/bin/losos");

    let unsigned = fake.run(&[]);
    assert_eq!(unsigned.status.code(), Some(1));
    assert!(text(&unsigned.stderr).contains(".sha256.sig"));

    Maker::new().sign(&fake);
    let stranger = fake.run(&[]);
    assert_eq!(stranger.status.code(), Some(1));
    assert!(text(&stranger.stderr).contains("not signed with the LosOS release key"));
    assert!(!installed.exists());

    maker.sign(&fake);
    let good = fake.run(&[]);
    assert!(good.status.success(), "{}", text(&good.stderr));
    assert!(text(&good.stdout).contains("signed with the LosOS release key"));
    assert!(installed.exists());
}
