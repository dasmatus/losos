//! More callers at once than `lososd` has workers.

use std::time::{Duration, Instant};

use super::daemon::Daemon;

#[test]
fn a_crowd_larger_than_the_workers_is_answered() {
    let daemon = Daemon::plain();
    let spare = daemon.spare();
    // Each field is a request of its own back to the same eight workers.
    let fields: Vec<_> = (0..16)
        .map(|at| format!("me{at}: whoami {{ spareKey }} box{at}: boxState {{ mode }}"))
        .collect();
    let query = format!("{{ {} }}", fields.join(" "));
    let started = Instant::now();
    std::thread::scope(|scope| {
        let ask = || {
            let reply = daemon.ask(&[("Authorization", &spare)], &query);
            assert_eq!(reply.status(), 200, "{reply:?}");
            assert!(reply.body()["errors"].is_null(), "{reply:?}");
            assert_eq!(reply.body()["data"].as_object().unwrap().len(), 32);
        };
        for _ in 0..48 {
            scope.spawn(ask);
        }
    });
    // A deadlock would end at the hop's own limit, 120 s.
    assert!(started.elapsed() < Duration::from_secs(60));
}
