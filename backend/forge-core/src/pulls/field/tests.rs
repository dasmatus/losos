use super::Field;

#[test]
fn an_empty_text_is_refused_in_its_own_words() {
    let said = |field: Field| field.filled(" \n").unwrap_err().into_message();
    assert_eq!(said(Field::Title), "A pull request needs a title.");
    assert_eq!(said(Field::LineComment), "A line comment is empty.");
    assert_eq!(said(Field::Reply), "The reply is empty.");
    assert_eq!(said(Field::Comment), "The comment is empty.");
}

#[test]
fn length_is_counted_in_characters() {
    assert!(Field::Title.fits(&"ž".repeat(255)).is_ok());
    assert_eq!(
        *Field::Title.fits(&"ž".repeat(256)).unwrap_err().message(),
        "The title is longer than 255 characters."
    );
    assert_eq!(
        *Field::Description
            .fits(&"a".repeat(65_537))
            .unwrap_err()
            .message(),
        "The description is longer than 65536 characters."
    );
}
