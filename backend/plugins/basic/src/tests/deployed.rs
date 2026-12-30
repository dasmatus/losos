//! What runs on the box, on the Store's page without a script.

use super::store::open;
use super::*;

#[test]
fn a_service_that_does_not_run_says_why_and_has_nothing_to_open() {
    let mut f = Fake::shop();
    f.set(
        "/api/services",
        json!({"services": [{
            "key": "service:ins-1", "kind": "service", "id": "ins-1", "name": "Films",
            "runAs": "notshared", "frontPort": 30002, "state": "failed",
            "message": "It keeps stopping by itself (exit code 1)."
        }]}),
    );
    let page = html(&open(&mut f, ""));
    assert!(page.contains("data-key=\"service:ins-1\""));
    assert!(page.contains("It keeps stopping by itself (exit code 1)."));
    assert!(!page.contains("http://losos.local:30002/"));
    assert!(page.contains("name=\"remove\" value=\"ins-1\""));
}
