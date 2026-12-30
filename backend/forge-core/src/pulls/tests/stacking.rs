use super::Sample;
use crate::pulls::{StackPlace, Stacks};
use crate::records::Issue;
use alloc::string::ToString;
use alloc::vec::Vec;

impl Sample {
    /// Open pull requests as `(number, head, base)`.
    fn open(pulls: &[(i64, &str, &str)]) -> Vec<Issue> {
        pulls
            .iter()
            .map(|(number, head, base)| {
                Sample::pull()
                    .with_number(*number)
                    .with_head_branch(Some((*head).to_string()))
                    .with_base_branch(Some((*base).to_string()))
            })
            .collect()
    }

    fn at(stacks: &Stacks, number: i64) -> Option<(usize, usize)> {
        let place = stacks.place(number)?;
        Some((place.place(), place.size()))
    }
}

#[test]
fn a_chain_is_counted_from_the_lowest() {
    let pulls = Sample::open(&[
        (9, "c", "b"),
        (8, "b", "a"),
        (7, "a", "main"),
        (5, "x", "main"),
    ]);
    let stacks = Stacks::of(&pulls);
    assert_eq!(stacks.place(7), Some(StackPlace::new(1, 3)));
    assert_eq!(Sample::at(&stacks, 8), Some((2, 3)));
    assert_eq!(Sample::at(&stacks, 9), Some((3, 3)));
    assert_eq!(Sample::at(&stacks, 5), None, "alone on main");
    assert_eq!(stacks.line(8), [7, 8, 9]);
    assert_eq!(stacks.line(5), [] as [i64; 0]);
    assert_eq!(stacks.line(404), [] as [i64; 0]);
}

#[test]
fn several_on_one_each_count_their_own_way() {
    let pulls = Sample::open(&[
        (1, "a", "main"),
        (2, "b", "a"),
        (3, "c", "b"),
        (4, "d", "a"),
    ]);
    let stacks = Stacks::of(&pulls);
    let all: Vec<_> = (1..=4).map(|number| Sample::at(&stacks, number)).collect();
    assert_eq!(
        all,
        [Some((1, 3)), Some((2, 3)), Some((3, 3)), Some((2, 2))]
    );
    assert_eq!(stacks.line(1), [1, 2, 3, 4]);
    assert_eq!(stacks.line(3), [1, 2, 3]);
    assert_eq!(stacks.line(4), [1, 4], "not what is beside it");
}

#[test]
fn a_circle_has_no_places_and_ends() {
    let pulls = Sample::open(&[
        (1, "a", "b"),
        (2, "b", "a"),
        (3, "c", "b"),
        (4, "self", "self"),
        (5, "e", "main"),
        (6, "f", "e"),
    ]);
    let stacks = Stacks::of(&pulls);
    for number in 1..=4 {
        assert_eq!(Sample::at(&stacks, number), None, "#{number}");
        assert_eq!(stacks.line(number), [] as [i64; 0]);
    }
    assert_eq!(Sample::at(&stacks, 6), Some((2, 2)));
}

#[test]
fn closed_ones_hold_no_stack_and_the_older_twin_does() {
    let mut pulls = Sample::open(&[(1, "a", "main"), (2, "b", "a")]);
    let closed = pulls.remove(0).with_closed(true);
    pulls.push(closed);
    assert_eq!(Sample::at(&Stacks::of(&pulls), 2), None);
    let twins = Sample::open(&[(4, "a", "next"), (3, "a", "main"), (5, "b", "a")]);
    let stacks = Stacks::of(&twins);
    assert_eq!(stacks.line(5), [3, 5]);
    assert_eq!(Sample::at(&stacks, 4), None);
}
