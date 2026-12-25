//! A note and a wiki page get help in links and tags, and nowhere else.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_editor_core::{Language, Offer};

use crate::{Note, Page, Vault};

struct Garden;

impl Garden {
    /// What is offered at the `|` in a note, or in a wiki page of a folder.
    fn offers(folder: Option<&str>, written: &str) -> Vec<Offer> {
        let at = written.find('|').unwrap_or(written.len());
        let text = written.replacen('|', "", 1);
        let units = written[..at].encode_utf16().count();
        let note = match folder {
            Some(folder) => Note::wiki(text, folder.to_string(), Garden),
            None => Note::new(text, Garden),
        };
        let offers = note.offers(units);
        offers.map_or_default(|offers| offers.offers().clone())
    }

    fn names(written: &str) -> Vec<String> {
        let offers = Garden::offers(None, written).into_iter();
        offers.map(|offer| offer.name().clone()).collect()
    }

    /// What choosing a name writes.
    fn writes(folder: Option<&str>, written: &str, name: &str) -> Option<String> {
        let mut offers = Garden::offers(folder, written).into_iter();
        let offer = offers.find(|offer| offer.name() == name)?;
        Some(offer.snippet().clone())
    }
}

impl Vault for Garden {
    fn pages(&self) -> Vec<Page> {
        let page = |path: &str| Page::new(path.to_string(), Vec::new());
        vec![
            Page::new("Garden/Compost.md".into(), vec!["Heap".into()]),
            page("Garden/Plan.note"),
            page("House/Plan.md"),
            page("Cost $5.md"),
            page("Not [this].md"),
            page("_Sidebar"),
            page("Guides/Getting-started"),
        ]
    }

    fn files(&self) -> Vec<String> {
        vec!["Garden/bed.png".into()]
    }

    fn tags(&self) -> Vec<String> {
        vec!["garden/beds".into(), "todo".into()]
    }

    fn text(&self, target: &str) -> Option<String> {
        let pages = self.pages();
        let path = Page::named(&pages, target)?.path();
        let text = "---\n# no: heading\n---\n# Layers\n```sh\n# not one\n```\n## Wet | dry ##\n";
        (path == "Garden/Compost.md").then(|| text.to_string())
    }
}

#[test]
fn a_link_offers_notes_by_the_shortest_name() {
    let written = |name| Garden::writes(None, "See [[|", name);
    assert_eq!(written("Compost").as_deref(), Some("Compost]]"));
    assert_eq!(written("Garden/Plan").as_deref(), Some("Garden/Plan]]"));
    assert_eq!(written("House/Plan").as_deref(), Some("House/Plan]]"));
    assert_eq!(written("Heap").as_deref(), Some("Compost|Heap]]"));
    assert_eq!(written("bed.png").as_deref(), Some("bed.png]]"));
    assert_eq!(written("Cost $5").as_deref(), Some("Cost \\$5]]"));
    assert_eq!(written("Not [this]"), None);
}

#[test]
fn a_closed_link_is_not_closed_twice() {
    let written = Garden::writes(None, "[[Co|]] and", "Compost");
    assert_eq!(written.as_deref(), Some("Compost"));
    let embed = Garden::writes(None, "![[|]]", "bed.png");
    assert_eq!(embed.as_deref(), Some("bed.png"));
}

#[test]
fn a_heading_comes_from_the_note_the_link_names() {
    for link in ["[[Compost#|", "[[garden/compost#|", "[[heap#La|"] {
        assert_eq!(Garden::names(link), ["Layers", "Wet dry"], "{link}");
    }
    assert_eq!(Garden::names("## Beds\n[[#|]]\n### Beds"), ["Beds"]);
    assert_eq!(Garden::names("[[Nobody#|"), Vec::<String>::new());
}

#[test]
fn tags_come_from_the_vault_and_the_text() {
    let names = Garden::names("#Spring and #TODO, then #ga|");
    assert_eq!(names, ["garden/beds", "todo", "Spring"]);
    assert_eq!(Garden::names("a #|").len(), 2);
    assert_eq!(Garden::names("#t|").len(), 2);
}

#[test]
fn ordinary_text_and_code_get_nothing() {
    for text in [
        "Comp|",
        "[[Compost]] and|",
        "[Compost|",
        "#|",
        "## |",
        "a#b|",
        "#12|",
        "`[[|",
        "``a ` [[|``",
        "```\n[[|\n```",
        "```js\n#ga|",
        "text\n\n    [[|\n",
        "---\ntags: #ga|\n---\n",
    ] {
        assert_eq!(Garden::names(text), Vec::<String>::new(), "{text}");
    }
}

/// What a link shows is the writer's own.
#[test]
fn the_label_of_a_link_gets_nothing() {
    let note = Note::new("[[Compost|He".to_string(), Garden);
    assert_eq!(note.offers(12), None);
}

#[test]
fn a_link_in_a_list_or_after_code_is_a_link() {
    for text in [
        "- one\n    - [[|",
        "- one\n\n    [[|",
        "`code` [[|",
        "```\ncode\n```\n[[|",
    ] {
        assert_ne!(Garden::names(text), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn a_wiki_links_by_title_from_the_folder_it_is_in() {
    let written = |folder, name| Garden::writes(Some(folder), "[[|", name);
    let started = "Guides/Getting started";
    let full = Some("Guides/Getting started|Getting started]]");
    assert_eq!(written("", started).as_deref(), full);
    let near = written("Guides", started);
    assert_eq!(near.as_deref(), Some("Getting started]]"));
    let up = written("House/Attic", started);
    let path = "../../Guides/Getting started|Getting started]]";
    assert_eq!(up.as_deref(), Some(path));
    assert_eq!(written("", "_Sidebar"), None);
    assert_eq!(Garden::offers(Some(""), "[[Compost#|"), Vec::new());
}
