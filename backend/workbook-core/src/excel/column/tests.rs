use super::Column;

#[test]
fn names_and_places_agree() {
    for index in 0..256 {
        assert_eq!(Column::index(&Column::name(index)), Ok(index));
    }
    assert_eq!(Column::name(25), "Z");
    assert_eq!(Column::name(26), "AA");
    assert_eq!(Column::name(702), "AAA");
    assert!(Column::index("IW").is_err());
    assert!(Column::index("").is_err());
}

#[test]
fn a_reference_is_letters_and_a_row() {
    assert_eq!(Column::reference("B7"), Ok((1, 7)));
    assert!(Column::reference("b7").is_err());
    assert!(Column::reference("B").is_err());
    assert!(Column::reference("7").is_err());
}
