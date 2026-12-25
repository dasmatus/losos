use super::scan::{Link, Scanned};
use alloc::string::String;

fn decode(path: &str) -> Option<String> {
    let text = percent_encoding::percent_decode_str(path).decode_utf8();
    text.ok().map(Into::into)
}

fn scan(text: &str) -> Scanned {
    Scanned::note(text, decode)
}

fn link(target: &str, embed: bool) -> Link {
    Link::new(target.into(), embed)
}

#[test]
fn front_matter_gives_title_tags_aliases_and_privacy() {
    let s = scan(
        "---\ntitle: \"Plans\"\ntags:\n  - work\n  - '#home/garden'\naliases: [Plan, \"The plan\"]\npublish: false\n---\n# Plans\n",
    );
    assert_eq!(s.title().as_deref(), Some("Plans"));
    assert_eq!(*s.tags(), ["work", "home/garden"]);
    assert_eq!(*s.aliases(), ["Plan", "The plan"]);
    assert!(s.private());
    let s = scan("---\ntags: one two #three\nprivate: true\n---\n");
    assert_eq!(*s.tags(), ["one", "two", "three"]);
    assert!(s.private());
    assert!(!scan("---\npublish: true\n---\n").private());
}

#[test]
fn no_front_matter_without_the_closing_line() {
    let s = scan("---\ntitle: x\nno end here #tag\n");
    assert_eq!(*s.title(), None);
}

#[test]
fn tags_in_the_text_but_not_in_code_comments_or_headings() {
    let s = scan(
        "# Heading #inhead\nSome #idea and #area/sub, not #1 or a#b.\n`#code` %%#hidden%%\n```\n#fenced\n```\n%%\n#gone\n%%\n#last",
    );
    assert_eq!(*s.tags(), ["inhead", "idea", "area/sub", "last"]);
}

#[test]
fn links_wiki_embeds_and_markdown() {
    let s = scan(
        "See [[Other note#Part|shown]] and ![[diagram.png|300]].\n[md](sub/Thing.md#x) ![pic](img/a%20b.png) [web](https://x.example) [[a\\|b]]\n`[[not]]`",
    );
    assert_eq!(
        *s.links(),
        [
            link("Other note", false),
            link("diagram.png", true),
            // A line's wikilinks, then its Markdown links.
            link("a", false),
            link("sub/Thing.md", false),
            link("img/a b.png", true),
        ]
    );
}

#[test]
fn a_heading_link_to_this_note_names_nothing() {
    assert_eq!(scan("[[#Only here]]").links().len(), 0);
}

#[test]
fn tags_once_whatever_their_case() {
    assert_eq!(
        *scan("---\ntags: Work\n---\n#work #Other").tags(),
        ["Work", "Other"]
    );
}
