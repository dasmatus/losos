//! What the box trusts, from files shipped with it.

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use x509_cert::Certificate;

use crate::gateway::ekcert::EkCert;

/// One published gateway image: the PCR 11 its unified kernel image leaves
/// behind, and the Authenticode hashes of every program the firmware may
/// start on the way to it (the image itself, the kernel inside it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Image {
    name: String,
    pcr11: String,
    apps: Vec<String>,
}

/// What the box trusts, from files shipped with it.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(
    get,
    set(images),
    edit(tpm_roots, payouts),
    with(tpm_roots, payouts),
    build
)]
pub struct Anchors {
    tpm_roots: Vec<Certificate>,
    /// The makers' intermediate CAs, for a gateway whose TPM does not carry
    /// its own chain.
    tpm_intermediates: Vec<Certificate>,
    images: Vec<Image>,
    /// Network to LosOS's payout address there. Empty: no gateway passes.
    payouts: BTreeMap<String, String>,
}

impl Anchors {
    /// The three files a box ships: TPM makers' certificates (PEM, roots and
    /// intermediates), the gateway images and the payout addresses (JSON).
    /// # Errors
    /// Which of the two JSON files does not read.
    pub fn from_texts(
        roots_pem: &str,
        images_json: &str,
        payouts_json: &str,
    ) -> Result<Anchors, String> {
        let (tpm_roots, tpm_intermediates) = Self::certificates(roots_pem)
            .into_iter()
            .partition(|c| c.tbs_certificate().subject() == c.tbs_certificate().issuer());
        Ok(Anchors {
            tpm_roots,
            tpm_intermediates,
            images: serde_json::from_str(images_json)
                .map_err(|e| format!("the gateway images: {e}"))?,
            payouts: serde_json::from_str(payouts_json)
                .map_err(|e| format!("the payout addresses: {e}"))?,
        })
    }

    /// Certificates from a PEM bundle; anything not a certificate block is
    /// skipped, and so is a block this box cannot parse: the makers' bundle
    /// carries a few in encodings no EK chain here needs.
    #[must_use]
    pub fn certificates(text: &str) -> Vec<Certificate> {
        let mut out = Vec::new();
        let mut body: Option<String> = None;
        for line in text.lines().map(str::trim) {
            if line == "-----BEGIN CERTIFICATE-----" {
                body = Some(String::new());
            } else if line == "-----END CERTIFICATE-----" {
                let b64 = body.take().unwrap_or_default();
                let Ok(der) = STANDARD.decode(b64) else {
                    continue;
                };
                if let Ok(cert) = EkCert::parse(&der) {
                    out.push(cert);
                }
            } else if let Some(text) = body.as_mut() {
                text.push_str(line);
            }
        }
        out
    }
}
