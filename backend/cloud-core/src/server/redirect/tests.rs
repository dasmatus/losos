use super::*;

#[test]
fn app_addresses_lead_to_the_web_app() {
    let to = |path: &str| match Redirect::of(path) {
        Some(Redirect::To(there)) => there,
        other => std::format!("{other:?}"),
    };
    assert_eq!(to("/index.php/login/v2/flow/aB1"), "/cloud/connect/aB1");
    assert_eq!(
        Redirect::of("/index.php/login/v2/flow/a/b"),
        Some(Redirect::Missing)
    );
    assert_eq!(to("/index.php/login/flow"), "/cloud/connect/v1");
    assert_eq!(to("/index.php/apps/files/x"), "/cloud/");
    assert_eq!(to("/"), "/cloud/");
    assert_eq!(to("/index.php/f/12"), "/cloud/files?fileid=12");
    assert_eq!(Redirect::of("/index.php/f/x"), None);
    assert_eq!(Redirect::of("/index.php/login/v2"), None);
}
