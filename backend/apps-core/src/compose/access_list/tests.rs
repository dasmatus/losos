use super::AccessList;

#[test]
fn a_named_user_is_added_and_the_rest_stays() {
    let mut list = AccessList::of_mode(0o700);
    list.allow(990, 1);
    list.allow(991, 5);
    list.allow(990, 1);
    let mut want = 2u32.to_le_bytes().to_vec();
    for (tag, perm, id) in [
        (0x01u16, 7u16, u32::MAX),
        (0x02, 1, 990),
        (0x02, 5, 991),
        (0x04, 0, u32::MAX),
        (0x10, 5, u32::MAX),
        (0x20, 0, u32::MAX),
    ] {
        want.extend(tag.to_le_bytes());
        want.extend(perm.to_le_bytes());
        want.extend(id.to_le_bytes());
    }
    assert_eq!(list.bytes(), want);
    assert_eq!(AccessList::parse(&want), Some(list));
    assert_eq!(AccessList::parse(&[1, 0, 0, 0]), None);
    assert_eq!(AccessList::parse(&[2, 0, 0, 0, 1]), None);
}

#[test]
fn what_the_mask_kept_from_others_stays_kept() {
    // 0700 on a folder with a list sets the mask to nothing.
    let mut raw = 2u32.to_le_bytes().to_vec();
    for (tag, perm, id) in [
        (0x01u16, 7u16, u32::MAX),
        (0x02, 7, 1500),
        (0x04, 5, u32::MAX),
        (0x10, 0, u32::MAX),
        (0x20, 0, u32::MAX),
    ] {
        raw.extend(tag.to_le_bytes());
        raw.extend(perm.to_le_bytes());
        raw.extend(id.to_le_bytes());
    }
    let mut list = AccessList::parse(&raw).unwrap();
    list.allow(990, 1);
    assert_eq!(list.entries[&(0x02, 1500)], 0);
    assert_eq!(list.entries[&(0x04, u32::MAX)], 0);
    assert_eq!(list.entries[&(0x02, 990)], 1);
    assert_eq!(list.entries[&(0x10, u32::MAX)], 1);
}
