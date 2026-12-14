//! `InlineVec`: a hand-rolled, allocation-free vector for the few
//! places in this crate where capacity is genuinely bounded.
//!
//! Why hand-rolled instead of `heapless`/`arrayvec`: this crate is
//! `no_std` + alloc with `unsafe_code = "forbid"` and otherwise
//! dependency-free except BLAKE3. A fixed-capacity inline buffer
//! for `Copy + Default` elements needs no unsafe and no dependency:
//! storage is a plain `[T; N]` array plus a length, and the slice
//! view is just `&buf[..len]`.
//!
//! Why the `Copy + Default` bound: without `unsafe` there is no
//! sound way to hand out `&[T]` over `[Option<T>; N]` slots (and
//! `MaybeUninit` transmutes are exactly what the crate forbids).
//! That bound fits the bounded buffers this crate actually has —
//! chunk bytes (`u8`, capped at `MAX_CHUNK`), ids, hex — and does
//! not pretend to fit unbounded lists (blob chunk lists, tree
//! entries), which stay `Vec` by necessity.
//!
//! Overflow is a value result, never a panic and never a silent
//! truncation: `push` hands the element back, `extend_from_slice`
//! is all-or-nothing.

//!
//! Files: `inline` is the vector, `access` its slice access, `iter`
//! its owning iterator.

mod access;
mod inline;
mod iter;

pub use inline::*;
pub use iter::*;
