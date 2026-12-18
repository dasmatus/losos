//! Number conversions without `as`: each one saturates or clamps where `as`
//! would wrap, and the float ones round exactly as `as` does.

/// A count, size or time as `SQLite`'s signed integer, capped at `i64::MAX`.
pub(crate) trait Signed {
    fn signed(self) -> i64;
}

impl Signed for u64 {
    fn signed(self) -> i64 {
        i64::try_from(self).unwrap_or(i64::MAX)
    }
}

impl Signed for usize {
    fn signed(self) -> i64 {
        i64::try_from(self).unwrap_or(i64::MAX)
    }
}

/// A stored integer as an unsigned one, a negative read as zero.
pub(crate) trait Unsigned {
    fn unsigned(self) -> u64;
}

impl Unsigned for i64 {
    fn unsigned(self) -> u64 {
        u64::try_from(self).unwrap_or(0)
    }
}

/// An integer as an index or length: negative is zero, too large is the most.
pub(crate) trait Index {
    fn index(self) -> usize;
}

impl Index for i64 {
    fn index(self) -> usize {
        usize::try_from(self.max(0)).unwrap_or(usize::MAX)
    }
}

impl Index for u64 {
    fn index(self) -> usize {
        usize::try_from(self).unwrap_or(usize::MAX)
    }
}

/// An integer as the nearest float, rounded once, the way `as` rounds it.
pub(crate) trait Float {
    fn float(self) -> f64;
}

impl Float for i64 {
    fn float(self) -> f64 {
        let high = i32::try_from(self >> 32).unwrap_or(0);
        let low = u32::try_from(self & 0xFFFF_FFFF).unwrap_or(0);
        f64::from(high) * 4_294_967_296.0 + f64::from(low)
    }
}

impl Float for u64 {
    fn float(self) -> f64 {
        let high = u32::try_from(self >> 32).unwrap_or(0);
        let low = u32::try_from(self & 0xFFFF_FFFF).unwrap_or(0);
        f64::from(high) * 4_294_967_296.0 + f64::from(low)
    }
}

/// A pixel count or index as the nearest `f32`, rounded once.
pub(crate) trait Single {
    fn single(self) -> f32;
}

impl Single for u32 {
    fn single(self) -> f32 {
        let high = u16::try_from(self >> 16).unwrap_or(0);
        let low = u16::try_from(self & 0xFFFF).unwrap_or(0);
        f32::from(high) * 65_536.0 + f32::from(low)
    }
}

impl Single for usize {
    fn single(self) -> f32 {
        u32::try_from(self).unwrap_or(u32::MAX).single()
    }
}

/// A float cut toward zero to a whole number, saturating and NaN as zero,
/// the way `as` does it, read off the float's bits.
pub(crate) trait Whole {
    fn whole(self) -> i64;
    fn whole_u32(self) -> u32;
}

impl Whole for f64 {
    fn whole(self) -> i64 {
        if self.is_nan() {
            return 0;
        }
        if self >= 9_223_372_036_854_775_807.0 {
            return i64::MAX;
        }
        if self <= -9_223_372_036_854_775_808.0 {
            return i64::MIN;
        }
        let bits = self.to_bits();
        let field = i32::try_from((bits >> 52) & 0x7FF).unwrap_or(0);
        if field == 0 {
            return 0;
        }
        let mantissa = (bits & 0x000F_FFFF_FFFF_FFFF) | 0x0010_0000_0000_0000;
        let shift = field - 1075;
        let size = if shift >= 0 {
            mantissa << shift.unsigned_abs()
        } else if shift > -64 {
            mantissa >> shift.unsigned_abs()
        } else {
            0
        };
        let size = i64::try_from(size).unwrap_or(i64::MAX);
        if self.is_sign_negative() {
            -size
        } else {
            size
        }
    }

    fn whole_u32(self) -> u32 {
        u32::try_from(self.whole().max(0)).unwrap_or(u32::MAX)
    }
}

impl Whole for f32 {
    fn whole(self) -> i64 {
        f64::from(self).whole()
    }

    fn whole_u32(self) -> u32 {
        f64::from(self).whole_u32()
    }
}

#[cfg(test)]
mod tests {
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
}
