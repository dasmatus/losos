use super::{ClaimWait, JobId};

#[test]
fn nobody_is_kept_longer_than_half_a_minute() {
    let seconds = |body: &str| serde_json::from_str::<ClaimWait>(body).unwrap().seconds();
    assert_eq!(seconds("{}"), 0);
    assert_eq!(seconds(r#"{"wait":20}"#), 20);
    assert_eq!(seconds(r#"{"wait":3600}"#), 30);
}

#[test]
fn an_id_is_written_one_way() {
    assert_eq!(JobId::read("7"), Some(7));
    for wrong in [
        "",
        "0",
        "-7",
        "+7",
        "07",
        " 7",
        "7a",
        "99999999999999999999",
    ] {
        assert_eq!(JobId::read(wrong), None, "{wrong}");
    }
}
