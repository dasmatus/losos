use super::TlsPin;
use crate::gateway::tpm_keys::TpmKeys;

#[test]
fn a_certificate_pins_to_its_key_and_nothing_else_parses() {
    let der = TpmKeys::CaCert.bytes();
    let pin = TlsPin::of(&der).unwrap();
    assert!(TlsPin(&pin).is_well_formed(), "{pin}");
    assert_eq!(TlsPin::of(&der).unwrap(), pin);
    assert_ne!(TlsPin::of(&TpmKeys::EkCert.bytes()).unwrap(), pin);
    assert!(TlsPin::of(b"not a certificate").is_err());
    assert!(!TlsPin("short").is_well_formed());
    assert!(!TlsPin(&"A".repeat(44)[..43]).is_well_formed());
}
