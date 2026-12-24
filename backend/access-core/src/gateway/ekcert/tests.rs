use core::slice::from_ref;

use super::*;
use crate::gateway::tpm_keys::TpmKeys;

#[test]
fn the_swtpm_certificate_names_its_ek_and_chains_to_its_ca() {
    let ek = Public::from_tpm2b(&TpmKeys::EkPub.bytes()).unwrap();
    let ak = Public::from_tpm2b(&TpmKeys::AkPub.bytes()).unwrap();
    let parsed = EkCert::parse(&TpmKeys::EkCert.bytes()).unwrap();
    let ca = EkCert::parse(&TpmKeys::CaCert.bytes()).unwrap();
    let cert = EkCert(&parsed);
    cert.certifies(&ek).unwrap();
    assert_eq!(cert.certifies(&ak), Err(CertError::WrongKey));
    cert.chains_to(&[], from_ref(&ca)).unwrap();
    // The CA as an intermediate still needs a root above it.
    assert_eq!(
        cert.chains_to(from_ref(&ca), &[]),
        Err(CertError::UnknownIssuer)
    );
    // A leaf is not its own root.
    assert_eq!(
        cert.chains_to(&[], from_ref(&parsed)),
        Err(CertError::UnknownIssuer)
    );
}

#[test]
fn a_tampered_certificate_does_not_chain() {
    let ca = EkCert::parse(&TpmKeys::CaCert.bytes()).unwrap();
    let mut der = TpmKeys::EkCert.bytes();
    // A byte inside the subject public key, well inside the TBS.
    der[300] ^= 1;
    let cert = EkCert::parse(&der).unwrap();
    assert_eq!(
        EkCert(&cert).chains_to(&[], from_ref(&ca)),
        Err(CertError::UnknownIssuer)
    );
    assert_eq!(EkCert::parse(b"junk").unwrap_err(), CertError::Malformed);
    let mut padded = TpmKeys::EkCert.bytes();
    padded.extend_from_slice(&[0, 0, 0xff]);
    assert!(EkCert::parse(&padded).is_ok());
    padded.push(1);
    assert_eq!(EkCert::parse(&padded).unwrap_err(), CertError::Malformed);
}
