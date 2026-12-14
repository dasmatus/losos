//! InlineVec against Vec.

use speedrun_core::smallvec::{CapacityError, InlineVec};
use tear_pbt::prelude::*;

#[derive(Clone, Debug)]
pub(crate) enum VecOp {
    Push(u8),
    Pop,
    Extend(Vec<u8>),
    Clear,
    Set(usize, u8),
}

pub(crate) fn vec_op() -> Gen<VecOp> {
    gens::one_of([
        gens::u8_range(0..=9).map(VecOp::Push),
        gens::constant(VecOp::Pop),
        gens::vec(gens::u8_range(0..=9), 0..=3).map(VecOp::Extend),
        gens::constant(VecOp::Clear),
        gens::tuple((gens::usize_range(0..=4), gens::u8_range(0..=9)))
            .map(|(i, v)| VecOp::Set(i, v)),
    ])
}

#[tear_pbt::test(runs = 300)]
fn inline_vec_behaves_like_a_bounded_vec() {
    property(gens::vec(vec_op(), 0..=20), |_cx, ops| {
        const CAP: usize = 4;
        let mut v: InlineVec<u8, CAP> = InlineVec::new();
        let mut want: Vec<u8> = Vec::new();
        for op in ops {
            match op {
                VecOp::Push(x) => {
                    let r = v.push(x);
                    if want.len() < CAP {
                        prop_assert_eq!(r, Ok(()));
                        want.push(x);
                    } else {
                        // Overflow hands the element back untouched.
                        prop_assert_eq!(r, Err(x));
                    }
                }
                VecOp::Pop => prop_assert_eq!(v.pop(), want.pop()),
                VecOp::Extend(xs) => {
                    let r = v.extend_from_slice(&xs);
                    if want.len() + xs.len() <= CAP {
                        prop_assert_eq!(r, Ok(()));
                        want.extend_from_slice(&xs);
                    } else {
                        // All or nothing.
                        prop_assert_eq!(r, Err(CapacityError));
                    }
                }
                VecOp::Clear => {
                    v.clear();
                    want.clear();
                }
                VecOp::Set(i, x) => {
                    if i < want.len() {
                        v[i] = x;
                        want[i] = x;
                    }
                }
            }
            prop_assert_eq!(v.as_slice(), want.as_slice());
            prop_assert_eq!(v.is_empty(), want.is_empty());
        }
        // Iteration from both ends meets in the middle.
        let mut it = v.clone().into_iter();
        let mut front = Vec::new();
        let mut back = Vec::new();
        while let Some(x) = it.next() {
            front.push(x);
            if let Some(x) = it.next_back() {
                back.push(x);
            }
        }
        back.reverse();
        front.extend(back);
        prop_assert_eq!(front, want.clone());
        prop_assert_eq!(
            InlineVec::<u8, CAP>::from_slice(&want).map(|v| v.as_slice().to_vec()),
            Ok(want.clone())
        );
    })
    .check();
}

#[tear_pbt::test]
fn inline_vec_refuses_a_slice_past_its_capacity() {
    property(gens::vec(gens::u8_range(0..=9), 3..=8), |_cx, xs| {
        prop_assert_eq!(InlineVec::<u8, 2>::from_slice(&xs), Err(CapacityError));
        prop_assert_eq!(InlineVec::<u8, 2>::capacity(), 2);
    })
    .check();
}
