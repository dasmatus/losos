use super::{Row, Sending};

#[test]
fn the_code_screen_names_the_page_without_its_scheme() {
    assert!(
        Sending::code("https://github.com/login/device", "ABCD-1234")
            .contains(&Row::Strong("github.com/login/device".into()))
    );
}

#[test]
fn a_report_not_sent_can_be_tried_again() {
    let rows = Sending::failed("the code ran out");
    assert!(rows.contains(&Row::Plain("The code ran out.".into())));
    assert!(rows.contains(&Row::Strong(
        "Press R to try again, any other key to go on.".into()
    )));
}
