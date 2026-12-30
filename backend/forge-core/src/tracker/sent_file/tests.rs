use super::SentFile;
use alloc::string::ToString;

#[test]
fn a_name_is_the_last_part_on_one_line() {
    let kept = |said: &str| SentFile::name(said).unwrap();
    assert_eq!(kept("výkres 1.pdf"), "výkres 1.pdf");
    assert_eq!(kept("C:\\plans\\a.png"), "a.png");
    assert_eq!(kept("../../etc/a\r\n.txt"), "a.txt");
    assert_eq!(kept(&"a".repeat(500)).len(), 200);
    for nothing in ["", "  ", "plans/", "..", "\n"] {
        assert!(SentFile::name(nothing).is_err(), "{nothing:?}");
    }
}

#[test]
fn only_pictures_and_recordings_are_shown() {
    let shown = |name: &str| SentFile::shown_as(name).unwrap_or_default().to_string();
    assert_eq!(shown("a.PNG"), "image/png");
    assert_eq!(shown("voice.ogg"), "audio/ogg");
    assert_eq!(shown("voice.webm"), "audio/webm");
    assert_eq!(shown("voice.m4a"), "audio/mp4");
    for saved in ["a.svg", "a.html", "a.pdf", "a", "png"] {
        assert_eq!(shown(saved), "", "{saved}");
    }
}
