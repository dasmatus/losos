//! Without Mesh CI a computer has no work.

use super::*;

#[test]
fn without_mesh_ci_a_computer_has_no_work() {
    let d = Daemon::start();
    let (_, joined) = join(&d, Who::Person("ada"), "laptop-7");
    let token = joined["token"].as_str().unwrap().to_string();
    let (status, _) = d.call("POST", "/api/directory/jobs/claim", Who::Bearer(&token), "");
    assert_eq!(status, 204);
}
