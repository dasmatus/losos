use super::Store;

#[test]
fn a_service_starts_with_a_name_the_box_takes() {
    assert_eq!(Store::service_name("Home Assistant"), "home-assistant");
    assert_eq!(Store::service_name("7zip & more!"), "zip-more");
    assert_eq!(Store::service_name("!!!"), "service");
}
