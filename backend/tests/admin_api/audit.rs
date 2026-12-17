//! When the audit log cannot be written, the routes still answer.

use super::*;

#[test]
fn mutating_routes_still_answer_when_the_audit_log_cannot_be_written() {
    // The audit path is fixed at /var/lib/losos/audit.log, which a test runner
    // usually cannot write. A failed append is journalled and must never turn
    // into a failed request; the append itself is covered by the guard.rs
    // unit tests.
    let daemon = Daemon::start(None);
    let token = daemon.token();
    let right = format!("Bearer {token}");
    let bad = format!("Bearer {}", flip_last(&token));

    assert_eq!(
        daemon.request("POST", "/api/grow", Some(&bad), None).status,
        401
    );
    assert_eq!(
        daemon
            .request("POST", "/api/change", Some(&right), Some("{}"))
            .status,
        400
    );
}
