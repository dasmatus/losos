use alloc::string::ToString;

use losos_editor_core::Language;

use super::Written;

#[test]
fn a_value_is_a_column_or_a_function() {
    let names = Written::names(Written::in_sheet("=|"));
    // A name with a space cannot stand in a formula, and a column of
    // formulas cannot be read by one.
    assert_eq!(names[..4], ["Item", "B", "Qty", "SUM"]);
    assert!(names.contains(&"C".to_string()));
    assert!(!names.contains(&"Total".to_string()));
    assert_eq!(
        Written::names(Written::in_sheet("=1+Q|"))[..3],
        ["Item", "B", "Qty"]
    );
}

#[test]
fn an_empty_cell_gets_the_sign_too() {
    assert_eq!(Written::snippet(Written::in_sheet("Q|"), "Qty"), "=Qty");
    assert_eq!(
        Written::snippet(Written::in_sheet("|"), "IF"),
        "=IF(${1}, ${2}, ${3})"
    );
    assert_eq!(
        Written::snippet(Written::in_sheet("=S|"), "SUM"),
        "SUM(${1})"
    );
    assert_eq!(
        Written::snippet(Written::in_sheet("=S|(Qty)"), "SUM"),
        "SUM"
    );
}

#[test]
fn a_sum_takes_the_rows_of_a_column() {
    let names = Written::names(Written::in_sheet("=SUM(|)"));
    assert_eq!(names[..3], ["B1:B9", "Qty1:Qty9", "Item1:Item9"]);
    assert_eq!(Written::names(Written::in_sheet("=SUM(Qty2:|)")), ["Qty9"]);
    let rounded = Written::names(Written::in_sheet("=ROUND(|"));
    assert_eq!(rounded[0], "Item");
}

#[test]
fn a_value_is_followed_by_a_word() {
    assert_eq!(
        Written::names(Written::in_sheet("=Qty > 2 |")),
        ["AND", "OR"]
    );
    assert!(Written::in_sheet("=\"a |\"").is_none());
    assert!(Written::in_sheet("=12|").is_none());
}

#[test]
fn a_call_names_its_argument() {
    let sheet = Written::sheet("=IF(Qty > ROUND(1, 2), ");
    let call = sheet.call(23).expect("a call");
    assert_eq!(
        (call.name().as_str(), call.argument(), call.at()),
        ("IF", 1, 1)
    );
    let inner = sheet.call(19).expect("a call");
    assert_eq!((inner.name().as_str(), inner.argument()), ("ROUND", 1));
    assert!(Written::sheet("=(1").call(3).is_none());
}

#[test]
fn a_word_under_the_pointer_says_what_it_is() {
    let sheet = Written::sheet("=Qty3 * b + sum(1)");
    let shape = |at| sheet.hover(at).map(|hover| hover.shape().clone());
    assert_eq!(shape(2).as_deref(), Some("Qty3: C3"));
    assert_eq!(shape(8).as_deref(), Some("b: Unit price"));
    assert_eq!(shape(13).as_deref(), Some("SUM(cells)"));
    assert_eq!(shape(6), None);
}

#[test]
fn mistakes_are_where_they_are() {
    let cases = [
        ("=Qty * 2", "", ""),
        ("=IF(Qty > 2 AND NOT A = \"x\", 1, TRUE)", "", ""),
        ("=SUM(Qty1:Qty9) / COUNT(Qty1:Qty9)", "", ""),
        ("Qty * 2", "start", "Qty * 2"),
        ("=Qty # 2", "letter", "#"),
        ("=\"a", "quote", "\"a"),
        ("=(Qty", "bracket", "("),
        ("=Qty)", "bracket", ")"),
        ("=SUMM(Qty)", "function", "SUMM"),
        ("=ROUND(Qty)", "arguments", "ROUND"),
        ("=IF(1, ROUND(Qty, 2))", "arguments", "IF"),
        ("=Price * 2", "column", "Price"),
        ("=Cena\u{17e} * 2", "column", "Cena\u{17e}"),
        ("=Total * 2", "formulas", "Total"),
        ("=Qty0", "row", "Qty0"),
        ("=SUM(Qty1:Item9)", "range", ":"),
        ("=SUM(Qty9:Qty1)", "range", ":"),
        ("=ROUND(Qty1:Qty9, 2)", "place", ":"),
        ("=Qty *", "whole", "*"),
        ("=Qty 2 + 3", "whole", "2"),
        ("=Qty * / 3", "whole", "/"),
        ("=IF(, 1, 2)", "whole", ","),
    ];
    for (text, says, under) in cases {
        let found = Written::flaws(&Written::sheet(text), text);
        let expected = (!says.is_empty()).then(|| (says.to_string(), under.to_string()));
        assert_eq!(
            found,
            expected.into_iter().collect::<alloc::vec::Vec<_>>(),
            "{text}"
        );
    }
}
