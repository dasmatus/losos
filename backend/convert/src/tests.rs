use super::{Float, Single, Whole};

#[test]
fn rounds_like_as() {
    let wholes = [
        (0.5, 0, 0),
        (-0.5, 0, 0),
        (1.9, 1, 1),
        (-1.9, -1, 0),
        (1e10, 10_000_000_000, u32::MAX),
    ];
    for (value, signed, unsigned) in wholes {
        assert_eq!(
            (value.whole(), value.whole_u32()),
            (signed, unsigned),
            "{value}"
        );
    }
    assert_eq!(
        (1e30.whole(), (-1e30).whole(), f64::NAN.whole()),
        (i64::MAX, i64::MIN, 0)
    );
    assert_eq!(4.5e18.whole(), 4_500_000_000_000_000_000);
    // Bit for bit: the rounding is exact, not near.
    let doubles = [
        (9_007_199_254_740_993i64.float(), 9_007_199_254_740_992.0f64),
        (
            (-9_007_199_254_740_993i64).float(),
            -9_007_199_254_740_992.0,
        ),
        (i64::MIN.float(), -9_223_372_036_854_775_808.0),
        (u64::MAX.float(), 18_446_744_073_709_551_616.0),
    ];
    for (got, want) in doubles {
        assert_eq!(got.to_bits(), want.to_bits());
    }
    assert_eq!(16_777_217u32.single().to_bits(), 16_777_216.0f32.to_bits());
    assert_eq!(u32::MAX.single().to_bits(), 4_294_967_296.0f32.to_bits());
}
