//! A `<Chart>`'s data as it reads, and the axis it is drawn against.

use super::chart_data::{Axis, Data, Refusal};

#[test]
fn entries_read_with_labels_and_values() {
    let d = Data::read("Jan: 4; Feb: 7,5\nMar: 5").expect("reads");
    assert_eq!(d.labels, ["Jan", "Feb", "Mar"]);
    assert_eq!(d.rows, [vec![4.0], vec![7.5], vec![5.0]]);
    assert_eq!(d.series(), 1);
}

#[test]
fn several_values_are_several_series() {
    let d = Data::read("Q1: 4 -2; Q2: 7 3").expect("reads");
    assert_eq!(d.series(), 2);
    assert_eq!(d.rows[0], [4.0, -2.0]);
}

#[test]
fn a_label_may_hold_a_colon() {
    let d = Data::read("10:00: 3; 11:00: 5").expect("reads");
    assert_eq!(d.labels, ["10:00", "11:00"]);
}

#[test]
fn bad_data_is_refused_with_a_reason() {
    assert_eq!(Data::read(" ; "), Err(Refusal::Empty));
    assert_eq!(Data::read("Jan 4"), Err(Refusal::NoLabel("Jan 4".into())));
    assert_eq!(
        Data::read("Jan: four"),
        Err(Refusal::NotANumber("four".into()))
    );
    assert_eq!(Data::read("Jan: 1 2; Feb: 3"), Err(Refusal::Uneven));
    assert_eq!(Data::read("A: inf"), Err(Refusal::NotANumber("inf".into())));
    let many = (0..65)
        .map(|i| format!("e{i}: 1"))
        .collect::<Vec<_>>()
        .join(";");
    assert_eq!(Data::read(&many), Err(Refusal::TooMany));
    assert_eq!(Data::read("A: 1 2 3 4 5 6 7"), Err(Refusal::TooMany));
}

#[test]
fn the_axis_is_round_and_holds_zero() {
    assert_eq!(
        Axis::nice(0.0, 7.0),
        Axis {
            lo: 0.0,
            hi: 8.0,
            step: 2.0
        }
    );
    assert_eq!(
        Axis::nice(0.0, 73.0),
        Axis {
            lo: 0.0,
            hi: 80.0,
            step: 20.0
        }
    );
    assert_eq!(
        Axis::nice(-3.0, 7.0),
        Axis {
            lo: -5.0,
            hi: 10.0,
            step: 5.0
        }
    );
    let d = Data::read("A: 12; B: 30").expect("reads");
    assert!(d.axis().lo.abs() < 1e-9);
    assert!((Axis::nice(0.0, 0.0).hi - 1.0).abs() < 1e-9);
}

#[test]
fn ticks_and_numbers_are_plain() {
    let a = Axis::nice(0.0, 1.0);
    assert_eq!(
        a.ticks()
            .iter()
            .map(|t| Axis::number(*t))
            .collect::<Vec<_>>(),
        ["0", "0.5", "1"]
    );
    assert_eq!(Axis::number(2.0), "2");
    assert_eq!(Axis::number(-0.001), "0");
    assert_eq!(Axis::number(1.25), "1.25");
    assert!((a.at(0.5) - 0.5).abs() < 1e-9);
}
