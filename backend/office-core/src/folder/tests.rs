use super::{CreateMode, FolderId, Sibling};

#[test]
fn an_id_names_a_file_under_the_folder_or_nothing() {
    assert_eq!(
        FolderId::components(&FolderId::of("Work/Plan.docx")).as_deref(),
        Some(["Work".into(), "Plan.docx".into()].as_slice())
    );
    for bad in [
        "../etc/passwd",
        "/etc/passwd",
        "Work/../Work/Plan.docx",
        "Work/.hidden.docx",
        "./Work",
        ".",
        "a\\b",
        "",
    ] {
        assert_eq!(FolderId::components(&FolderId::of(bad)), None, "{bad}");
    }
    assert_eq!(FolderId::components("zz"), None);
    assert_eq!(FolderId::components("abc"), None);
}

#[test]
fn an_id_that_is_not_ascii_names_nothing() {
    for bad in ["€a", "a€", "2fé", "éé", "a😀abc", "4€1"] {
        assert_eq!(FolderId::components(bad), None, "{bad}");
    }
}

#[test]
fn a_sibling_is_a_plain_relative_name() {
    assert_eq!(
        Sibling::components("./images/tent.png").as_deref(),
        Some(["images".into(), "tent.png".into()].as_slice())
    );
    for bad in ["..", "images/../tent.png", "/etc/passwd", "a\\b", "", "."] {
        assert_eq!(Sibling::components(bad), None, "{bad:?}");
    }
}

#[test]
fn a_taken_name_is_numbered_refused_or_replaced() {
    let taken = |name: &str| matches!(name, "Plan.pdf" | "Plan (2).pdf");
    assert_eq!(
        CreateMode::Unique.free_name("Plan.pdf", taken).as_deref(),
        Some("Plan (3).pdf")
    );
    assert_eq!(CreateMode::Exact.free_name("Plan.pdf", taken), None);
    assert_eq!(
        CreateMode::Overwrite
            .free_name("Plan.pdf", taken)
            .as_deref(),
        Some("Plan.pdf")
    );
}
