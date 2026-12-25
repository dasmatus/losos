use alloc::{vec, vec::Vec};

use super::*;

/// A log with the header, then PCR 4: an action, a separator and two
/// programs.
pub(crate) fn log(apps: &[[u8; 32]]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&EventKind::NoAction.code().to_le_bytes());
    out.extend_from_slice(&[0; 20]);
    let mut header = EventLog::spec_id().to_vec();
    header.extend_from_slice(&[0, 0, 0, 0, 0, 2, 0, 2]);
    header.extend_from_slice(&2u32.to_le_bytes());
    header.extend_from_slice(&0x0004u16.to_le_bytes());
    header.extend_from_slice(&20u16.to_le_bytes());
    header.extend_from_slice(&Algorithm::Sha256.id().to_le_bytes());
    header.extend_from_slice(&32u16.to_le_bytes());
    header.push(0);
    out.extend_from_slice(&u32::try_from(header.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&header);
    let mut push = |pcr: u32, kind: u32, digest: [u8; 32], data: &[u8]| {
        out.extend_from_slice(&pcr.to_le_bytes());
        out.extend_from_slice(&kind.to_le_bytes());
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&0x0004u16.to_le_bytes());
        out.extend_from_slice(&[0xaa; 20]);
        out.extend_from_slice(&Algorithm::Sha256.id().to_le_bytes());
        out.extend_from_slice(&digest);
        out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        out.extend_from_slice(data);
    };
    push(
        4,
        EventKind::EfiAction.code(),
        [1; 32],
        b"Calling EFI Application from Boot Option",
    );
    push(4, EventKind::Separator.code(), [2; 32], &[0, 0, 0, 0]);
    push(7, 0x8000_0001, [9; 32], b"SecureBoot");
    for a in apps {
        push(4, EventKind::BootServicesApplication.code(), *a, b"");
    }
    out
}

#[test]
fn a_log_parses_replays_and_names_its_programs() {
    let events = EventLog::parse(&log(&[[3; 32], [4; 32]])).unwrap();
    assert_eq!(events.len(), 5);
    assert_eq!(
        EventLog(&events).boot_applications(),
        Ok(vec![[3; 32], [4; 32]])
    );
    let mut pcr = Pcr::default();
    for d in [[1u8; 32], [2; 32], [3; 32], [4; 32]] {
        pcr = pcr.extend(&d);
    }
    assert_eq!(EventLog(&events).replay(4), pcr.value());
}

#[test]
fn anything_else_in_pcr_4_is_refused_and_garbage_is_an_error() {
    let mut events = EventLog::parse(&log(&[[3; 32]])).unwrap();
    events.push(Event {
        pcr: 4,
        kind: 0x0000_000d,
        sha256: [5; 32],
        data: vec![],
    });
    assert_eq!(EventLog(&events).boot_applications(), Err(0x0000_000d));
    assert!(EventLog::parse(&[]).is_err());
    assert!(EventLog::parse(&[0; 64]).is_err());
    let full = log(&[[3; 32]]);
    assert!(EventLog::parse(&full[..full.len() - 3]).is_err());
}
