use alloc::vec;
use alloc::vec::Vec;

use losos_hivemind::ObjectId;

use super::Batches;
use crate::frames::Frame;

fn sizes(objects: &[usize]) -> Vec<usize> {
    let mut batches = Batches::of("ab");
    for size in objects {
        batches.add(ObjectId::new([1; 32]), vec![0; *size]);
    }
    let count = |frame| match frame {
        Frame::Objects { objects, .. } => objects.len(),
        _ => usize::MAX,
    };
    batches.finish().into_iter().map(count).collect()
}

#[test]
fn an_answer_always_ends_with_one_empty_frame() {
    let half = 4 * 1024 * 1024;
    assert_eq!(sizes(&[]), [0]);
    assert_eq!(sizes(&[1, 1]), [2, 0]);
    assert_eq!(sizes(&[half, half]), [2, 0]);
    assert_eq!(sizes(&[half, half, 1]), [2, 1, 0]);
}
