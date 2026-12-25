//! What a gateway's quoted PCRs say it booted.

use alloc::{format, string::ToString, vec};

use sha2::{Digest, Sha256};

use super::wire::Field;
use super::{Anchors, AttestAnswer, Image, Refusal};
use crate::gateway::eventlog::EventLog;
use crate::gateway::tpm::{Algorithm, Attest, Pcr};

/// What the quoted PCRs hold: 4, 11 and 15.
#[derive(losos_fields::Fields)]
#[fields(copy(settings))]
pub struct Measured {
    boot: [u8; 32],
    kernel: [u8; 32],
    settings: [u8; 32],
}

impl Measured {
    /// The PCRs quoted, in index order.
    #[must_use]
    pub const fn pcrs() -> [u8; 3] {
        [4, 11, 15]
    }

    /// The qualifying data of the quote: binds it to this box's nonce and to
    /// the edge key the passport names.
    #[must_use]
    pub fn qualifying_data(nonce: &str, edge_key: &str) -> [u8; 32] {
        Sha256::digest(format!("losos-gateway-quote-v1\n{nonce}\n{edge_key}\n")).into()
    }

    /// The value PCR 15 holds on an untouched gateway: one extend, with the
    /// settings file's SHA-256, from zero.
    #[must_use]
    pub fn expected_pcr15(settings: &str) -> [u8; 32] {
        Pcr::default()
            .extend(&Sha256::digest(settings.as_bytes()))
            .value()
    }

    /// The values the gateway sent, once they prove to be the quoted ones.
    pub(super) fn read(attest: &Attest, answer: &AttestAnswer) -> Result<Measured, Refusal> {
        if *attest.selection() != vec![(Algorithm::Sha256.id(), Self::pcrs().to_vec())] {
            return Err(Refusal::malformed(
                "the quote is not over SHA-256 PCRs 4, 11 and 15",
            ));
        }
        let mut values = [[0u8; 32]; 3];
        for (slot, index) in values.iter_mut().zip(Self::pcrs()) {
            let text = answer
                .pcrs()
                .get(&index.to_string())
                .ok_or_else(|| Refusal::malformed(format!("PCR {index} is missing")))?;
            *slot = Field::new("a PCR", text)
                .hex()?
                .try_into()
                .map_err(|_| Refusal::malformed("a PCR is not 32 bytes"))?;
        }
        if *attest.pcr_digest() != Pcr::quoted(&values) {
            return Err(Refusal::Forged("the PCR values are not the ones quoted"));
        }
        let [boot, kernel, settings] = values;
        Ok(Measured {
            boot,
            kernel,
            settings,
        })
    }

    /// The published image the gateway runs, when the firmware started
    /// nothing but its programs on the way to it.
    pub(super) fn image<'a>(
        &self,
        answer: &AttestAnswer,
        anchors: &'a Anchors,
    ) -> Result<&'a Image, Refusal> {
        let events = EventLog::parse(&Field::new("the event log", answer.event_log()).base64()?)
            .map_err(Refusal::malformed)?;
        let log = EventLog::new(&events);
        if log.replay(4) != self.boot {
            return Err(Refusal::Forged("the event log is not the history of PCR 4"));
        }
        let apps = log.boot_applications().map_err(Refusal::UnknownBootEvent)?;
        let kernel = hex::encode(self.kernel);
        let image = anchors
            .images()
            .iter()
            .find(|image| image.pcr11().eq_ignore_ascii_case(&kernel))
            .ok_or(Refusal::UnknownImage)?;
        let known = |app: &[u8; 32]| {
            let app = hex::encode(app);
            image.apps().iter().any(|ok| ok.eq_ignore_ascii_case(&app))
        };
        if apps.is_empty() || !apps.iter().all(known) {
            return Err(Refusal::BootPath);
        }
        Ok(image)
    }
}
