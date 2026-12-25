use super::Le;

#[test]
fn numbers_are_little_endian_and_never_cut() {
    let bytes = [1, 2, 0, 0, 0, 0, 0, 0, 9];
    assert_eq!(Le(&bytes).u16(0), Ok(0x0201));
    assert_eq!(Le(&bytes).u32(0), Ok(0x0201));
    assert_eq!(Le(&bytes).u64(1), Ok(0x0900_0000_0000_0002));
    assert_eq!(Le(&bytes).u16(8).unwrap_err(), "truncated BIFF");
}
