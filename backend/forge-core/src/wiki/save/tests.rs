use super::*;
use alloc::vec;

struct Sample;

impl Sample {
    fn pages() -> Pages {
        Pages::among(vec![("guides/Set-up.markdown".into(), "aa".into(), 5)])
    }

    fn save(sha: Option<&str>, message: Option<&str>) -> Save {
        Save {
            text: "Water".into(),
            sha: sha.map(String::from),
            message: message.map(String::from),
        }
    }

    fn planned(file: &str, message: &str) -> Planned {
        Planned {
            file: file.into(),
            message: message.into(),
        }
    }
}

#[test]
fn a_page_is_written_over_only_as_it_was_read() {
    let pages = Sample::pages();
    assert_eq!(
        Sample::save(Some("aa"), None).plan(&pages, "guides/set-up"),
        Ok(Sample::planned("guides/Set-up.markdown", "Update Set up"))
    );
    assert_eq!(
        Sample::save(None, None).plan(&pages, "New-page"),
        Ok(Sample::planned("New-page.md", "Add New page"))
    );
    for (sha, name) in [
        (Some("bb"), "guides/Set-up"),
        (None, "guides/Set-up"),
        (Some("aa"), "New-page"),
    ] {
        let refused = Sample::save(sha, None).plan(&pages, name).unwrap_err();
        assert_eq!(refused.status(), 409, "{name}");
    }
}

#[test]
fn a_message_is_kept_unless_it_is_blank() {
    let message = |text: &str| {
        let save = Sample::save(None, Some(text));
        save.plan(&Pages::default(), "Home").unwrap().message
    };
    assert_eq!(message("  Say more "), "Say more");
    assert_eq!(message("  "), "Add Home");
    assert_eq!(message(&"é".repeat(600)), "é".repeat(500));
}

#[test]
fn a_page_is_removed_only_as_it_was_read() {
    let pages = Sample::pages();
    let gone = Sample::planned("guides/Set-up.markdown", "Delete Set up");
    for sha in [None, Some("aa")] {
        let planned = Planned::removal(&pages, "Guides/set-up", sha);
        assert_eq!(planned, Ok(gone.clone()));
    }
    let status = |name, sha| Planned::removal(&pages, name, sha).unwrap_err().status();
    assert_eq!(status("guides/Set-up", Some("bb")), 409);
    assert_eq!(status("Home", Some("bb")), 404);
}
