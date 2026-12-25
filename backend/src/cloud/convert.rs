//! Number conversions without `as`, from their own crate, so the `no_std`
//! crates use the same ones.

pub(crate) use losos_convert::{Float, Index, Signed, Single, Unsigned, Whole};
