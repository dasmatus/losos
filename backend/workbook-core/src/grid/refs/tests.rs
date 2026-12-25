use super::RowRefs;
use alloc::vec::Vec;

#[test]
fn places_neither_overlap_nor_repeat() {
    let numbers: Vec<u64> = (1..=100).filter(|number| number % 2 == 0).collect();
    let others = [(8, 9), (2, 5), (4, 6), (300, 400)].into();
    let refs = RowRefs { own: 0, others };
    assert_eq!(refs.places(&numbers), [(0, 4)]);
}
