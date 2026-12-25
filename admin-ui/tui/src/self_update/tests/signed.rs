//! A release under the release key: signed, unsigned, signed by somebody
//! else, and an old one offered under a new tag.

use rcgen::SigningKey as _;
use sha2::{Digest, Sha256};

use super::common::{io, machine};
use crate::self_update::key::ReleaseKey;
use crate::self_update::{Options, SelfUpdate};

/// The maker of a release, and what is put beside the program on GitHub.
struct Maker {
    pair: rcgen::KeyPair,
}

impl Maker {
    fn new() -> Maker {
        Maker {
            pair: rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519).unwrap(),
        }
    }

    fn key(&self) -> ReleaseKey {
        ReleaseKey::parse(&self.pair.public_key_pem())
            .unwrap()
            .unwrap()
    }

    /// `sha256sum`'s line for a program published as `tag`.
    fn sums(tag: &str) -> String {
        let digest = hex::encode(Sha256::digest(b"new binary"));
        format!("{digest}  losos-linux-x86_64-{tag}\n")
    }

    fn sign(&self, sums: &str) -> Vec<u8> {
        self.pair.sign(sums.as_bytes()).unwrap()
    }

    /// Update to release v9.9.9 made of `sums` and `signature`, and answer
    /// with the installed file and the refusal's code.
    fn update(&self, sums: &str, signature: Option<&[u8]>) -> (Vec<u8>, Option<String>) {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let base = format!("http://{}", server.server_addr().to_ip().unwrap());
        let name = "losos-linux-x86_64-v9.9.9";
        let mut files = vec![name.to_string(), format!("{name}.sha256")];
        if signature.is_some() {
            files.push(format!("{name}.sha256.sig"));
        }
        let assets: Vec<_> = files
            .iter()
            .map(|file| serde_json::json!({"name": file, "browser_download_url": format!("{base}/{file}")}))
            .collect();
        let release = serde_json::json!({"tag_name": "v9.9.9", "assets": assets}).to_string();
        let (sums, signature) = (sums.to_string(), signature.unwrap_or_default().to_vec());
        std::thread::spawn(move || {
            for request in server.incoming_requests() {
                let body = match request.url().rsplit('.').next() {
                    _ if request.url().contains("/releases/") => release.clone().into_bytes(),
                    Some("sig") => signature.clone(),
                    Some("sha256") => sums.clone().into_bytes(),
                    _ => b"new binary".to_vec(),
                };
                let _ = request.respond(tiny_http::Response::from_data(body));
            }
        });
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("losos");
        std::fs::write(&exe, b"old").unwrap();
        let ran = SelfUpdate::run_with_paths(
            &mut io().0,
            &Options::default(),
            &base,
            "0.1.0",
            &exe,
            &machine(Some(self.key())),
        );
        let refused = ran.err().map(|problem| problem.code().to_string());
        (std::fs::read(&exe).unwrap(), refused)
    }
}

#[test]
fn a_release_signed_with_the_key_is_installed() {
    let maker = Maker::new();
    let sums = Maker::sums("v9.9.9");
    let signature = maker.sign(&sums);
    assert_eq!(
        maker.update(&sums, Some(&signature)),
        (b"new binary".to_vec(), None)
    );
}

#[test]
fn a_release_without_a_good_signature_is_refused() {
    let maker = Maker::new();
    let sums = Maker::sums("v9.9.9");
    let refused = (
        b"old".to_vec(),
        Some("losos::self_update::signature".to_string()),
    );
    assert_eq!(maker.update(&sums, None), refused, "unsigned");
    let stranger = Maker::new().sign(&sums);
    assert_eq!(maker.update(&sums, Some(&stranger)), refused, "stranger");
    let old = Maker::sums("v0.8.0");
    let signature = maker.sign(&old);
    assert_eq!(maker.update(&old, Some(&signature)), refused, "old release");
}

#[test]
fn the_key_file_holds_an_ed25519_key() {
    assert!(ReleaseKey::built_in().unwrap().is_some());
    assert_eq!(ReleaseKey::parse("No key yet.").unwrap(), None);
    let other = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
    for bad in [
        other.public_key_pem(),
        "-----BEGIN PUBLIC KEY-----\nAAAA\n-----END PUBLIC KEY-----".into(),
        "-----BEGIN PUBLIC KEY-----".into(),
        "-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----".into(),
    ] {
        assert!(ReleaseKey::parse(&bad).is_err(), "{bad}");
    }
}
