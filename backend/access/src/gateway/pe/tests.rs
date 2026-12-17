use super::*;

/// The smallest PE32+ these functions accept: headers, one section.
pub(crate) fn tiny_pe(body: &[u8]) -> Vec<u8> {
    let mut pe = vec![0u8; 0x200];
    pe[..2].copy_from_slice(b"MZ");
    pe[0x3c..0x40].copy_from_slice(&0x40u32.to_le_bytes());
    pe[0x40..0x44].copy_from_slice(b"PE\0\0");
    let coff = 0x44;
    pe[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
    pe[coff + 16..coff + 18].copy_from_slice(&240u16.to_le_bytes());
    let opt = coff + 20;
    pe[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
    pe[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes());
    pe[opt + 64..opt + 68].copy_from_slice(&0xdead_beefu32.to_le_bytes());
    pe[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
    let table = opt + 240;
    pe[table..table + 6].copy_from_slice(b".linux");
    let size = u32::try_from(body.len()).unwrap();
    pe[table + 8..table + 12].copy_from_slice(&size.to_le_bytes());
    pe[table + 16..table + 20].copy_from_slice(&size.to_le_bytes());
    pe[table + 20..table + 24].copy_from_slice(&0x200u32.to_le_bytes());
    pe.extend_from_slice(body);
    pe
}

#[test]
fn the_checksum_is_not_hashed_and_the_sections_are() {
    let a = tiny_pe(b"kernel");
    let mut b = a.clone();
    let opt = 0x44 + 20;
    b[opt + 64] ^= 0xff;
    assert_eq!(authenticode_sha256(&a), authenticode_sha256(&b));
    let c = tiny_pe(b"kernal");
    assert_ne!(authenticode_sha256(&a), authenticode_sha256(&c));
    assert_eq!(section(&a, ".linux").unwrap(), Some(&b"kernel"[..]));
    assert_eq!(section(&a, ".initrd").unwrap(), None);
    assert_eq!(sections(&a).unwrap()[0].name, ".linux");
}

#[test]
fn not_a_pe_is_an_error() {
    assert!(authenticode_sha256(b"hello").is_err());
    assert!(authenticode_sha256(&[]).is_err());
    let mut bad = tiny_pe(b"x");
    bad[0x40] = b'X';
    assert!(authenticode_sha256(&bad).is_err());
}
