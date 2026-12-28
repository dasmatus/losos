use super::*;

#[test]
fn md4_matches_rfc_1320() {
    for (input, want) in [
        ("", "31D6CFE0D16AE931B73C59D7E0C089C0"),
        ("a", "BDE52CB31DE33E46245E05FBDBD6FB24"),
        ("abc", "A448017AAF21D8525FC10AE87AA6729D"),
        ("message digest", "D9130A8164549FE818874806E1C7014B"),
        (
            "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
            "E33B4DDC9C38F2199C3E7B164FCC0536",
        ),
    ] {
        let digest = NtHash(Md4::digest(input.as_bytes()));
        assert_eq!(digest.hex(), want, "{input:?}");
    }
}

#[test]
fn nt_hash_is_md4_of_utf16() {
    // The value Samba's own `smbpasswd` writes for "password".
    assert_eq!(
        NtHash::of("password").hex(),
        "8846F7EAEE8FB117AD06BDD830B7586C"
    );
}
