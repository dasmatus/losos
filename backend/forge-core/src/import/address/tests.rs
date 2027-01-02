use super::Address;
use std::string::String;

fn read(text: &str) -> Option<String> {
    Address::parse(text).map(|one| std::format!("{} {}", one.host(), one.path()))
}

#[test]
fn an_address_is_taken_however_it_is_written() {
    for text in [
        "https://github.com/dasmatus/losos",
        "http://www.github.com/dasmatus/losos/",
        " github.com/dasmatus/losos ",
        "git@github.com:dasmatus/losos",
        "ssh://git@github.com:22/dasmatus/losos",
        "https://github.com/dasmatus/losos?tab=files#top",
        "dasmatus/losos",
    ] {
        let whole = "github.com dasmatus/losos";
        assert_eq!(read(text).as_deref(), Some(whole), "{text}");
    }
    for (text, whole) in [
        (
            "https://Git.Example.org:8443/~eva/notes.git",
            "git.example.org:8443 ~eva/notes.git",
        ),
        (
            "https://gitlab.com/a/b/c/-/merge_requests/3",
            "gitlab.com a/b/c",
        ),
        ("https://codeberg.org/eva", "codeberg.org eva"),
    ] {
        assert_eq!(read(text).as_deref(), Some(whole), "{text}");
    }
}

#[test]
fn nothing_else_is() {
    for text in [
        "",
        "losos",
        "https://github.com",
        "https://localhost/a/b",
        "https://git.example.org:99999/a",
        "https://eva:secret@git.example.org/a/b",
        "https://git.example.org/das matus/losos",
        "https://git.example.org/a\"/b",
        "https://-x.example.org/a/b",
        "ext::sh -c touch",
        "file:///etc/passwd",
        "dasmatus/..",
        "das@matus/losos",
        "--upload-pack=x/y",
        "-/../losos",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}
