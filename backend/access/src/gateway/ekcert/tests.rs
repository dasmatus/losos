use super::*;
use crate::gateway::tpm::tests::vectors;

fn hex(s: &str) -> Vec<u8> {
    hex::decode(s).unwrap()
}

#[test]
fn the_swtpm_certificate_names_its_ek_and_chains_to_its_ca() {
    let ek = Public::from_tpm2b(&hex(vectors::EK_PUB)).unwrap();
    let ak = Public::from_tpm2b(&hex(vectors::AK_PUB)).unwrap();
    let cert = parse(&hex(vectors::EK_CERT)).unwrap();
    let ca = parse(&hex(vectors::CA_CERT)).unwrap();
    certifies(&cert, &ek).unwrap();
    assert_eq!(certifies(&cert, &ak), Err(CertError::WrongKey));
    chains_to(&cert, &[], std::slice::from_ref(&ca)).unwrap();
    // The CA as an intermediate still needs a root above it.
    assert_eq!(
        chains_to(&cert, std::slice::from_ref(&ca), &[]),
        Err(CertError::UnknownIssuer)
    );
    // A leaf is not its own root.
    assert_eq!(
        chains_to(&cert, &[], std::slice::from_ref(&cert)),
        Err(CertError::UnknownIssuer)
    );
}

#[test]
fn a_tampered_certificate_does_not_chain() {
    let ca = parse(&hex(vectors::CA_CERT)).unwrap();
    let mut der = hex(vectors::EK_CERT);
    // A byte inside the subject public key, well inside the TBS.
    der[300] ^= 1;
    let cert = parse(&der).unwrap();
    assert_eq!(
        chains_to(&cert, &[], std::slice::from_ref(&ca)),
        Err(CertError::UnknownIssuer)
    );
    assert_eq!(parse(b"junk").unwrap_err(), CertError::Malformed);
    let mut padded = hex(vectors::EK_CERT);
    padded.extend_from_slice(&[0, 0, 0xff]);
    assert!(parse(&padded).is_ok());
    padded.push(1);
    assert_eq!(parse(&padded).unwrap_err(), CertError::Malformed);
}
