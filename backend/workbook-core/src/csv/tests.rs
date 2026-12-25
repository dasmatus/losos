use super::CsvText;
use alloc::format;

#[test]
fn text_that_starts_like_a_formula_is_marked_as_text() {
    for text in [
        "=1+1",
        "+SUM(A1)",
        "-2+3",
        "@cmd",
        "  =1+1",
        "\t=1",
        "\u{feff}=1",
        "＝1",
    ] {
        assert_eq!(CsvText(text).cell(), format!("'{text}"));
    }
    assert_eq!(
        CsvText("=HYPERLINK(\"http://a\",\"b\")").cell(),
        "\"'=HYPERLINK(\"\"http://a\"\",\"\"b\"\")\""
    );
    assert_eq!(CsvText("\r=1").cell(), "\"'\r=1\"");
}

#[test]
fn figures_and_plain_text_are_written_as_they_are() {
    for text in [
        "-5",
        "+3.2",
        "-1e-7",
        "+421 900 123 456",
        "-",
        "a=b",
        "it's",
        "'quoted'",
        "",
    ] {
        assert_eq!(CsvText(text).cell(), text);
    }
    assert_eq!(CsvText("-3,5").cell(), "\"-3,5\"");
}

#[test]
fn taking_one_apostrophe_off_gives_the_text_back() {
    for text in ["=1", "'=1", "''=1", " -a", "'plain", "-5"] {
        let cell = CsvText(text).cell();
        let back = if CsvText(&cell).reads_as_formula() {
            &cell[1..]
        } else {
            &cell
        };
        assert_eq!(back, text);
    }
}
