//! What the gateway's last answer means for a box connected to it.

use crate::{EdgeAnswer, Joining};
use std::format;

fn standing(text: &str) -> Joining {
    EdgeAnswer::joining(EdgeAnswer::parse(text).as_ref(), "http://office.local:8443")
}

fn said(rest: &str) -> Joining {
    standing(&format!(r#"{{"url":"http://office.local:8443/",{rest}}}"#))
}

#[test]
fn only_a_gateway_that_took_the_box_and_manages_boxes_has_it() {
    assert_eq!(said(r#""taken":true,"manages":true"#), Joining::Done);
    assert_eq!(
        said(r#""taken":true,"manages":false"#),
        Joining::ManagesNone
    );
    assert_eq!(said(r#""taken":false,"status":409"#), Joining::NameTaken);
    assert_eq!(said(r#""taken":false,"status":401"#), Joining::Refused);
    assert_eq!(said(r#""taken":false,"status":503"#), Joining::Silent);
    assert_eq!(said(r#""taken":false,"status":null"#), Joining::Silent);
}

#[test]
fn another_edges_answer_or_none_is_still_waiting() {
    assert_eq!(
        standing(r#"{"url":"http://garage.local:8443","taken":true,"manages":true}"#),
        Joining::Waiting
    );
    assert_eq!(standing("half a fi"), Joining::Waiting);
    assert_eq!(standing(""), Joining::Waiting);
}
