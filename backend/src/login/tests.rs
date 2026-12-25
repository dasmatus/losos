use super::*;

#[test]
fn rules_and_dates_round_trip_and_an_unknown_date_starts_now() {
    let dir = assert_fs::TempDir::new().unwrap();
    let login = Login::nobody(dir.path());
    assert_eq!(login.rules(), Rules::default());
    let rules = Rules::new(true, 90);
    login.set_rules(rules).unwrap();
    assert_eq!(login.rules(), rules);
    assert!(login
        .set_rules(Rules::new(false, MAX_PASSWORD_DAYS + 1))
        .is_err());
    assert_eq!(login.password_set("eva", 500), 500);
    assert_eq!(
        login.password_set("eva", 900),
        500,
        "the first sight is kept"
    );
    login.record_password("eva", 1000).unwrap();
    assert_eq!(login.password_set("eva", 2000), 1000);
    login.forget("eva").unwrap();
    assert_eq!(login.password_set("eva", 3000), 3000);
}
