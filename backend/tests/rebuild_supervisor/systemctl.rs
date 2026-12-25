//! What systemctl prints.

use losos_ctl::supervisor::classify_show;
use losos_ctl::supervisor::Poll;

#[test]
fn the_shapes_systemctl_actually_prints() {
    // `systemctl show <unit> --value -p ActiveState -p ExecMainStatus`, as
    // observed against a running systemd.
    assert_eq!(classify_show(Some("active\n0\n")), Poll::Wait);
    assert_eq!(classify_show(Some("failed\n1\n")), Poll::Done(1));
    assert_eq!(classify_show(Some("failed\n100\n")), Poll::Done(100));
    // A transient unit that exits 0 is garbage-collected immediately, and
    // `systemctl show` answers for a unit it has never heard of exactly as it
    // does for one that finished cleanly. Both really are a rebuild that ended
    // in 0 here, which is why this is `Done` and not `Unknown` — and why the
    // module refuses `--collect`, which would erase the failures too.
    assert_eq!(classify_show(Some("inactive\n0\n")), Poll::Done(0));
    // The property list cut short, or no output at all.
    assert_eq!(classify_show(Some("active\n")), Poll::Unknown);
    assert_eq!(classify_show(Some("")), Poll::Unknown);
}
