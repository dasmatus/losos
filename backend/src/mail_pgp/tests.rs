use super::*;
use base64::Engine as _;
use pgp::composed::{EncryptionCaps, KeyType, SecretKeyParamsBuilder, SubkeyParamsBuilder};
use pgp::crypto::ecc_curve::ECCCurve;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
#[cfg(test)]
mod outside_keys;

mod fetching;
mod keys;

fn key(uid: &str, password: Option<&str>) -> SignedSecretKey {
    let mut rng = rand::rng();
    let sub = SubkeyParamsBuilder::default()
        .key_type(KeyType::ECDH(ECCCurve::Curve25519Legacy))
        .can_encrypt(EncryptionCaps::All)
        .build()
        .unwrap();
    let mut params = SecretKeyParamsBuilder::default();
    params
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id(uid.into())
        .subkeys(vec![sub]);
    let mut key = params.build().unwrap().generate(&mut rng).unwrap();
    if let Some(p) = password {
        let pw = pgp::types::Password::from(p);
        key.primary_key.set_password(&mut rng, &pw).unwrap();
        for sub in &mut key.secret_subkeys {
            sub.key.set_password(&mut rng, &pw).unwrap();
        }
    }
    key
}

fn armored_public(k: &SignedSecretKey) -> String {
    k.to_public_key()
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}

/// Seals by keeping the bytes, so the store's bookkeeping runs without
/// systemd-creds.
#[derive(Default)]
struct Jar(Mutex<BTreeMap<PathBuf, Vec<u8>>>);

impl crate::credentials::Seal for Jar {
    fn seal(
        &self,
        _name: &str,
        _key: crate::credentials::Key,
        value: &[u8],
        out: &Path,
    ) -> std::io::Result<()> {
        std::fs::write(out, b"sealed")?;
        self.0
            .lock()
            .unwrap()
            .insert(out.to_path_buf(), value.to_vec());
        Ok(())
    }
    fn open(&self, _name: &str, path: &Path) -> std::io::Result<Vec<u8>> {
        self.0
            .lock()
            .unwrap()
            .get(path)
            .cloned()
            .ok_or_else(|| std::io::Error::other("not sealed"))
    }
    fn restart(&self, _units: &[String]) -> std::io::Result<()> {
        Ok(())
    }
}

#[derive(Default)]
struct Web(Mutex<BTreeMap<String, Vec<u8>>>, Mutex<Vec<String>>);

struct Shared(Arc<Web>);

impl Fetch for Shared {
    fn get(&self, url: &str) -> Option<Vec<u8>> {
        self.0 .1.lock().unwrap().push(url.to_string());
        self.0 .0.lock().unwrap().get(url).cloned()
    }
}

fn store(name: &str) -> (Keys, Arc<Jar>, Arc<Web>, PathBuf) {
    let dir = std::env::temp_dir().join(format!("losos-mail-pgp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let jar = Arc::new(Jar::default());
    let web = Arc::new(Web::default());
    let keys = Keys::new(
        dir.join("keys"),
        dir.join("wkd"),
        "mattbox.home.arpa".into(),
        Some("https://keys.example.net"),
        Box::new(jar.clone()),
        Box::new(Shared(web.clone())),
    );
    (keys, jar, web, dir)
}
