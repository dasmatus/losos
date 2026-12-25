use super::*;

#[test]
fn left_out_empty_and_named_are_three_things() {
    assert_eq!(NumberIn::asked(None), Ok(NumberIn::Only));
    assert_eq!(NumberIn::asked(Some("")), Ok(NumberIn::Nowhere));
    assert_eq!(
        NumberIn::asked(Some("eva/site")),
        Ok(NumberIn::Named("eva", "site"))
    );
    assert_eq!(
        NumberIn::asked(Some("site")),
        Err(Refusal::bad("A repository is owner/name."))
    );
}

#[test]
fn a_project_of_one_repository_numbers_in_it() {
    assert_eq!(NumberIn::only(&[7]), Some(7));
    assert_eq!(NumberIn::only(&[]), None);
    assert_eq!(NumberIn::only(&[7, 8]), None);
    assert_eq!(NumberIn::check_linked(&[7, 8], 8), Ok(()));
    assert!(NumberIn::check_linked(&[7], 8).is_err());
}
