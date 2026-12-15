//! `InlineVec`: a fixed-capacity vector with no allocation, for `Copy +
//! Default` elements (safe Rust cannot hand out `&[T]` over empty slots).
//! It fits the bounded buffers here (chunk bytes, ids, hex), not unbounded
//! lists. Overflow is a value, never a panic or truncation. Files: `inline`
//! is the vector, `access` its slice access, `iter` its owning iterator.

//!
//! Files: `inline` is the vector, `access` its slice access, `iter`
//! its owning iterator.

mod access;
mod inline;
mod iter;

pub use inline::*;
pub use iter::*;
