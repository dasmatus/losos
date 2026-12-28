use super::*;

#[test]
fn a_poll_names_its_token_in_a_form() {
    assert_eq!(Flow::token("a=b&token=x%2By"), "x+y");
    assert_eq!(Flow::token("mytoken=x"), "");
}

#[test]
fn addresses_are_on_the_origin_the_app_used() {
    let flow = Flow {
        origin: "https://box.local",
    };
    let started = flow.started("p", "l");
    assert_eq!(
        started["poll"]["endpoint"],
        "https://box.local/index.php/login/v2/poll"
    );
    assert_eq!(
        started["login"],
        "https://box.local/index.php/login/v2/flow/l"
    );
    let password = String::from_utf8(alloc::vec![b'p', b'w']).unwrap();
    assert_eq!(
        flow.granted("eva", &password)["server"],
        "https://box.local"
    );
}
