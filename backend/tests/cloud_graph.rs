//! LosOS Cloud's GraphQL APIs over HTTP on a temporary folder. Every field
//! is asked for everything its type has, on real answers, so a field the
//! schema promises and a route leaves out turns a test red.

#[path = "cloud_graph/desk.rs"]
mod desk;
#[path = "cloud_graph/doors.rs"]
mod doors;
#[path = "cloud_graph/files.rs"]
mod files;
#[path = "cloud_graph/notes.rs"]
mod notes;
#[path = "cloud_graph/pim.rs"]
mod pim;
#[path = "cloud_graph/sharing.rs"]
mod sharing;

#[test]
fn every_field_is_asked_somewhere() {
    let asked = [
        include_str!("cloud_graph/doors.rs"),
        include_str!("cloud_graph/files.rs"),
        include_str!("cloud_graph/notes.rs"),
        include_str!("cloud_graph/pim.rs"),
        include_str!("cloud_graph/sharing.rs"),
    ]
    .concat();
    let fields = desk::Desk::operations();
    for (field, _) in fields.iter() {
        assert!(
            asked.contains(&format!("\"{field}\"")),
            "nothing asks {field}"
        );
    }
}
