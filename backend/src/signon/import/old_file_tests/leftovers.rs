//! Rows the old file held that are not carried, or only sat in its log.

use super::Move;
use crate::signon::factor::rows::Rows;

#[test]
fn what_a_power_cut_left_in_the_old_files_log_comes_over() {
    let moved = Move::new();
    let sealed = moved.sealed("eva");
    moved.old(|rows| rows.put_app("oma", b"x", 1, 1).expect("app"));
    let running = moved.sqlite();
    running
        .execute(
            "INSERT INTO totp (name, sealed, created, used_step) VALUES ('eva', ?1, 5, 40)",
            [&sealed],
        )
        .expect("row");
    let cut = Move::new();
    for ending in ["", "-wal"] {
        let name = format!("sessions.sqlite3{ending}");
        std::fs::copy(moved.dir.path().join(&name), cut.dir.path().join(&name)).expect("copy");
    }
    assert_eq!(cut.carry(&["eva"]).apps().carried(), 1);
    assert!(cut.dir.path().join("sessions.sqlite3-wal").exists());
    let app = Rows::new(&cut.new).app("eva").expect("read").expect("kept");
    assert_eq!(*app.sealed(), sealed);
}
