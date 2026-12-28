use super::Members;
use alloc::vec::Vec;

#[test]
fn only_the_three_members_pass() {
    assert_eq!(Members::safe("./workbook.db"), Ok("workbook.db"));
    for name in ["/workbook.db", "\\a", "a/../workbook.db", "..", "a\0"] {
        assert!(Members::safe(name).unwrap_err().starts_with("unsafe"));
    }
    for name in ["other", "a..b", "document.mdx/x"] {
        assert!(Members::safe(name).unwrap_err().starts_with("unexpected"));
    }
}

#[test]
fn entries_are_counted_and_measured() {
    assert!(Members::check("workbook.db", false, 1).is_err());
    assert!(Members::check("workbook.db", true, 64 << 20).is_ok());
    assert!(Members::check("workbook.db", true, (64 << 20) + 1).is_err());
    let mut members = Members::default();
    for _ in 0..16 {
        members.enter().unwrap();
    }
    assert!(members.enter().is_err());
    assert!(members.keep("workbook.db".into(), 1, Vec::new()).is_err());
    members.keep("workbook.db".into(), 0, Vec::new()).unwrap();
    assert_eq!(members.get("workbook.db"), Ok(&[][..]));
    assert_eq!(
        members.get("manifest.json").unwrap_err(),
        "no manifest.json in the archive"
    );
}
