use super::Stop;
use alloc::format;

#[test]
fn a_failure_leaves_the_screen_pointer_out() {
    let shown = format!(
        "/etc/losos/disko-script failed (exit status: 7); {}",
        Stop::tty2_hint()
    );
    assert_eq!(
        Stop::message(&shown),
        "/etc/losos/disko-script failed (exit status: 7)"
    );
}

#[test]
fn a_handbook_page_has_a_public_address() {
    assert_eq!(
        Stop::handbook_url("install/troubleshooting"),
        "https://losos.dasmat.us/install/troubleshooting/"
    );
}
