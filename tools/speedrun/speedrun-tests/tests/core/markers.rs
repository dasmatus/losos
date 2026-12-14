//! Line merges: conflict markers hold each side whole, and only
//! where the sides really collide.

use crate::fixtures::*;

use speedrun_core::merge::{has_conflict_markers, merge_text_with_markers};
use tear_pbt::prelude::*;

pub(crate) fn take_side(text: &[u8], ours: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut side: Option<bool> = None; // Some(true) in ours, Some(false) in theirs
    for line in text.split_inclusive(|b| *b == b'\n') {
        if line.starts_with(b"<<<<<<< ") {
            side = Some(true);
        } else if line == b"=======\n" && side.is_some() {
            side = Some(false);
        } else if line.starts_with(b">>>>>>> ") {
            side = None;
        } else if side.is_none() || side == Some(ours) {
            out.extend_from_slice(line);
        }
    }
    out
}

#[tear_pbt::test(runs = 300)]
fn conflict_markers_hold_each_side_whole() {
    property(
        (
            base_lines_gen(),
            gens::usize_range(0..=9),
            gens::usize_range(0..=3),
            gens::vec(
                gens::constant_from(["O1".to_string(), "O2".to_string()]),
                0..=3,
            ),
            gens::vec(
                gens::constant_from(["T1".to_string(), "T2".to_string()]),
                0..=3,
            ),
        ),
        |cx, (base, at, span, ours_new, theirs_new)| {
            assume!(at < base.len());
            let end = (at + span).min(base.len());
            // Both sides rewrite the same run of lines differently.
            let rewrite = |new: &[String]| {
                let mut v = base[..at].to_vec();
                v.extend_from_slice(new);
                v.extend_from_slice(&base[end..]);
                lines_text(&v)
            };
            let (b, o, t) = (lines_text(&base), rewrite(&ours_new), rewrite(&theirs_new));
            assume!(o != t && o != b && t != b);
            let text = merge_text_with_markers(&b, &o, &t, "ours", "theirs").unwrap();
            cx.collect(if has_conflict_markers(&text) {
                "marked"
            } else {
                "merged clean"
            });
            if has_conflict_markers(&text) {
                // Taking either side of every block gives that side back.
                prop_assert_eq!(take_side(&text, true), o);
                prop_assert_eq!(take_side(&text, false), t);
            }
            prop_assert!(!has_conflict_markers(&o) && !has_conflict_markers(&t));
        },
    )
    .check();
}

#[tear_pbt::test]
fn disjoint_edits_get_no_markers() {
    property(
        (
            base_lines_gen(),
            gens::usize_range(0..=9),
            gens::usize_range(0..=9),
        ),
        |_cx, (base, i, j)| {
            assume!(i < base.len() && j < base.len() && i != j);
            let mut ours = base.clone();
            ours[i] = "OURS".into();
            let mut theirs = base.clone();
            theirs[j] = "THEIRS".into();
            let text = merge_text_with_markers(
                &lines_text(&base),
                &lines_text(&ours),
                &lines_text(&theirs),
                "o",
                "t",
            )
            .unwrap();
            let mut both = base.clone();
            both[i] = "OURS".into();
            both[j] = "THEIRS".into();
            prop_assert_eq!(text, lines_text(&both));
        },
    )
    .check();
}

#[tear_pbt::test]
fn binary_content_gets_no_markers() {
    property(
        (gens::bytes_len(0..=16), gens::bytes_len(0..=16)),
        |_cx, (a, b)| {
            let mut ours = vec![0u8];
            ours.extend_from_slice(&a);
            let mut theirs = vec![0u8];
            theirs.extend_from_slice(&b);
            prop_assert!(merge_text_with_markers(b"\0", &ours, &theirs, "o", "t").is_none());
        },
    )
    .check();
}
