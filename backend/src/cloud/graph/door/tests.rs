//! The doors open, and the schemas are what the people behind them get.

use crate::cloud::graph::Api;

#[test]
fn every_door_opens_and_no_kept_route_is_a_field_too() {
    for api in [Api::Cloud, Api::Sites] {
        let door = api.door();
        assert!(door.schema.routes().len() > 2);
        for (field, route) in door.schema.routes() {
            let below = route.pattern().strip_prefix(door.prefix);
            assert!(below.is_some_and(|rest| rest.starts_with('/')), "{field}");
            assert!(!door.kept.contains(route), "{field} is kept as well");
        }
        for route in door.kept.iter() {
            assert!(route.pattern().starts_with(door.prefix), "{route:?}");
        }
    }
}

#[test]
fn a_door_lets_in_the_kept_routes_and_no_other_spelling_of_them() {
    let door = Api::Cloud.door();
    assert!(door.lets_in("GET", "/cloud/api/preview/7"));
    assert!(door.lets_in("HEAD", "/cloud/api/files/content"));
    assert!(door.lets_in("PUT", "/cloud/api/files/content"));
    for (method, path) in [
        ("DELETE", "/cloud/api/files/content"),
        ("GET", "/cloud/api/files"),
        ("GET", "/cloud/api/files/content/"),
        ("GET", "/cloud/api//files/content"),
        ("GET", "/cloud/api/files/%63ontent"),
        ("GET", "/cloud/api/preview/"),
        ("GET", "/cloud/api/preview/7/8"),
        ("GET", "/cloud/api"),
    ] {
        assert!(!door.lets_in(method, path), "{method} {path}");
    }
}
