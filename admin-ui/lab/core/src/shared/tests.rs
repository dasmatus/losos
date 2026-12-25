use super::Repair;

#[test]
fn puts_back_lost_and_doubled_commas() {
    assert_eq!(Repair::commas("[1,,2,]"), "[1,2]");
    assert_eq!(Repair::commas("{\"a\":1\n\"b\":2}"), "{\"a\":1,\n\"b\":2}");
    assert_eq!(Repair::commas("[\"x,]\"]"), "[\"x,]\"]");
}
