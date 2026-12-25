//! A software passkey for the tests: a P-256 key in memory that answers
//! `navigator.credentials` options as a browser and a security key would.
//! Only outside crates here, so the library's unit tests include it too.

use base64::Engine;
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_ASN1_SIGNING};
use serde_json::{json, Value};

/// One key on a pretend device.
#[derive(losos_fields::Fields)]
#[fields(get(id, handle), set(counter, checks_person))]
pub(crate) struct SoftKey {
    pair: EcdsaKeyPair,
    id: Vec<u8>,
    counter: u32,
    handle: Vec<u8>,
    /// Whether the device checks a PIN before it signs.
    checks_person: bool,
}

/// base64url without padding, as browsers write it.
pub(crate) fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

fn unb64(text: &str) -> Vec<u8> {
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text)
        .expect("base64url")
}

/// The CBOR the key writes: numbers, byte and text strings, maps.
enum Cbor {
    Int(i64),
    Bytes(Vec<u8>),
    Text(&'static str),
    Map(Vec<(Cbor, Cbor)>),
}

fn head(out: &mut Vec<u8>, major: u8, argument: u64) {
    let major = major << 5;
    match argument {
        0..=23 => out.push(major | u8::try_from(argument).expect("small")),
        24..=255 => out.extend([major | 0x18, u8::try_from(argument).expect("byte")]),
        _ => {
            out.push(major | 0x19);
            out.extend(u16::try_from(argument).expect("short").to_be_bytes());
        }
    }
}

fn cbor(value: &Cbor) -> Vec<u8> {
    let mut out = Vec::new();
    let length = |len: usize| u64::try_from(len).expect("fits");
    match value {
        Cbor::Int(number) if *number >= 0 => head(&mut out, 0, number.unsigned_abs()),
        Cbor::Int(number) => head(&mut out, 1, number.unsigned_abs() - 1),
        Cbor::Bytes(bytes) => {
            head(&mut out, 2, length(bytes.len()));
            out.extend(bytes);
        }
        Cbor::Text(text) => {
            head(&mut out, 3, length(text.len()));
            out.extend(text.as_bytes());
        }
        Cbor::Map(entries) => {
            head(&mut out, 5, length(entries.len()));
            for (key, item) in entries {
                out.extend(cbor(key));
                out.extend(cbor(item));
            }
        }
    }
    out
}

impl SoftKey {
    /// A new key with a random id.
    pub(crate) fn new() -> SoftKey {
        let rng = SystemRandom::new();
        let pkcs8 =
            EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng).expect("key");
        let pair = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, pkcs8.as_ref(), &rng)
            .expect("pair");
        let mut id = vec![0_u8; 16];
        ring::rand::SecureRandom::fill(&rng, &mut id).expect("random");
        SoftKey {
            pair,
            id,
            counter: 0,
            handle: Vec::new(),
            checks_person: true,
        }
    }

    /// The public key as COSE.
    pub(crate) fn cose(&self) -> Vec<u8> {
        let point = self.pair.public_key().as_ref();
        let int = Cbor::Int;
        cbor(&Cbor::Map(vec![
            (int(1), int(2)),
            (int(3), int(-7)),
            (int(-1), int(1)),
            (int(-2), Cbor::Bytes(point[1..33].to_vec())),
            (int(-3), Cbor::Bytes(point[33..65].to_vec())),
        ]))
    }

    fn auth_data(&self, rp_id: &str, attested: bool) -> Vec<u8> {
        let mut out = ring::digest::digest(&ring::digest::SHA256, rp_id.as_bytes())
            .as_ref()
            .to_vec();
        let flags =
            0x01 | if self.checks_person { 0x04 } else { 0 } | if attested { 0x40 } else { 0 };
        out.push(flags);
        out.extend_from_slice(&self.counter.to_be_bytes());
        if attested {
            out.extend_from_slice(&[0_u8; 16]);
            out.extend_from_slice(
                &u16::try_from(self.id.len())
                    .expect("short id")
                    .to_be_bytes(),
            );
            out.extend_from_slice(&self.id);
            out.extend_from_slice(&self.cose());
        }
        out
    }

    fn client_data(kind: &str, options: &Value, origin: &str) -> Vec<u8> {
        let challenge = options["publicKey"]["challenge"]
            .as_str()
            .expect("challenge");
        serde_json::to_vec(&json!({ "type": kind, "challenge": challenge, "origin": origin, "crossOrigin": false }))
            .expect("json")
    }

    /// Answer creation `options` as a page at `origin`.
    pub(crate) fn create(&mut self, options: &Value, origin: &str) -> Value {
        let rp_id = options["publicKey"]["rp"]["id"]
            .as_str()
            .expect("rp")
            .to_owned();
        self.handle = unb64(
            options["publicKey"]["user"]["id"]
                .as_str()
                .expect("user id"),
        );
        let object = Cbor::Map(vec![
            (Cbor::Text("fmt"), Cbor::Text("none")),
            (Cbor::Text("attStmt"), Cbor::Map(Vec::new())),
            (
                Cbor::Text("authData"),
                Cbor::Bytes(self.auth_data(&rp_id, true)),
            ),
        ]);
        json!({
            "id": b64(&self.id), "rawId": b64(&self.id), "type": "public-key",
            "response": {
                "clientDataJSON": b64(&Self::client_data("webauthn.create", options, origin)),
                "attestationObject": b64(&cbor(&object)),
            },
        })
    }

    /// Answer sign-in `options` as a page at `origin`.
    pub(crate) fn get(&mut self, options: &Value, origin: &str) -> Value {
        self.counter += 1;
        let rp_id = options["publicKey"]["rpId"].as_str().expect("rp id");
        let data = self.auth_data(rp_id, false);
        let client = Self::client_data("webauthn.get", options, origin);
        let mut message = data.clone();
        message.extend_from_slice(ring::digest::digest(&ring::digest::SHA256, &client).as_ref());
        let signature = self
            .pair
            .sign(&SystemRandom::new(), &message)
            .expect("sign");
        json!({
            "id": b64(&self.id), "rawId": b64(&self.id), "type": "public-key",
            "response": {
                "clientDataJSON": b64(&client),
                "authenticatorData": b64(&data),
                "signature": b64(signature.as_ref()),
                "userHandle": b64(&self.handle),
            },
        })
    }
}
