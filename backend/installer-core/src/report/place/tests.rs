use super::Place;

#[test]
fn a_stop_before_the_first_step_has_a_name_too() {
    let mut place = Place::before_the_first_step();
    assert_eq!(place, Place::default());
    assert_eq!(place.name(), "Preparing the installer");
    place.title = "Copying".into();
    assert_eq!(place.name(), "Copying");
}
