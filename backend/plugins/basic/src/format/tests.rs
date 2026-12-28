use super::*;

#[test]
fn bytes_read_like_the_script_pages() {
    assert_eq!(bytes_1024(Locale::En, Some(512)), "512 B");
    assert_eq!(bytes_1024(Locale::En, Some(1536)), "1.5 KB");
    assert_eq!(
        bytes_1024(Locale::De, Some(5 * 1024 * 1024 * 1024 / 2)),
        "2,5 GB"
    );
    assert_eq!(
        bytes_1024(Locale::En, Some(40 * 1024 * 1024 * 1024)),
        "40 GB"
    );
    assert_eq!(bytes_1024(Locale::En, None), "—");
    let m = Messages::from_pairs(Locale::En, &[]);
    assert_eq!(bytes_1000(&m, 2_500_000_000), "2.5 GB");
    assert_eq!(bytes_1000(&m, 25_000_000_000), "25 GB");
    assert_eq!(percent(1, 3), 33);
    assert_eq!(percent(5, 0), 0);
}
