use super::*;

impl EdgePipe {
    /// A stand-in for curl, for the tests.
    pub(in crate::vm_upload) fn of_script(script: &str) -> anyhow::Result<Self> {
        Self::start(Command::new("sh").args(["-c", script]), None)
    }
}

#[test]
fn only_the_upload_route_with_a_ticket_is_written_into_the_config() {
    let ticket = "ab".repeat(32);
    let good = format!("/market/vm-images/upload/{ticket}");
    assert!(EdgePipe::is_upload_path(&good));
    assert!(!EdgePipe::is_upload_path("/market/vm-images/upload/short"));
    assert!(!EdgePipe::is_upload_path(&format!(
        "{good}\"\nurl = \"https://elsewhere"
    )));
    assert!(!EdgePipe::is_upload_path(&format!(
        "/market/orders/{ticket}"
    )));
}
