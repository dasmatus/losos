use super::*;

#[test]
fn remember_salts_from_the_kernel_and_replays() {
    // Drawn at run time: the test is about equality, not about a value.
    let bytes = crate::io_backend::random_bytes::<32>().expect("the system's randomness");
    let pw = String::from_utf8_lossy(&bytes).into_owned();
    let mut receipts = Receipts::default();
    receipts.remember("notshared", &pw);
    assert_eq!(receipts.replay(&pw), Some("notshared"));
}
