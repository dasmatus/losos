use alloc::string::String;

use super::Mounted;
use crate::record::Record;

#[test]
fn a_mounted_volume_tells_how_safe_it_is() {
    let boxes = ["alpha", "beta", "gamma"].map(String::from);
    let record = Record::build()
        .name("mesh.db".into())
        .id("a1".into())
        .blocks(16)
        .boxes(boxes.to_vec())
        .sealed(false)
        .done();
    let away = record.shown("db", None);
    assert_eq!(away["Status"]["state"], "ready");
    assert_eq!(
        (&away["Name"], &away["Mountpoint"]),
        (&"db".into(), &"".into())
    );
    assert!(away["Status"].get("current").is_none());
    for (count, state) in [(3, "ready"), (2, "degraded"), (1, "stalled")] {
        let here = Mounted {
            at: "/data".into(),
            current: &boxes[..count],
        };
        let shown = record.shown("db", Some(&here));
        assert_eq!(shown["Status"]["state"], state);
        assert_eq!(shown["Mountpoint"], "/data");
    }
}
