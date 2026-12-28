use super::Download;

#[test]
fn a_file_is_named_after_its_id() {
    assert_eq!(
        Download::Csv.disposition("0a"),
        "attachment; filename=\"0a.csv\""
    );
}
