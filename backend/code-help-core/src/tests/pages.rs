use alloc::{string::String, vec::Vec};

use losos_editor_core::Language;

use super::Written;
use crate::PageFile;

#[test]
fn a_page_offers_its_own_blocks_first() {
    let written = Written::new("mdx:overview", "# Home\n\n<|");
    assert_eq!(
        written.names().first().map(String::as_str),
        Some("Applying")
    );
    assert!(written.has("Callout") && !written.has("Disk"));
    let offer = written.offer("Apps").map(|offer| offer.snippet().clone());
    assert_eq!(offer.as_deref(), Some("Apps />"));
    assert!(Written::new("mdx:settings.storage", "<|").has("Disk"));
}

#[test]
fn a_block_is_found_by_its_name_at_the_start_of_a_line() {
    let offer = Written::new("mdx:overview", "# Home\n\nRec|").offer("RecentFiles");
    let snippet = offer.map(|offer| offer.snippet().clone());
    assert_eq!(snippet.as_deref(), Some("<RecentFiles />"));
    assert_eq!(Written::new("mdx:overview", "Some Rec|").names(), [""; 0]);
    assert_eq!(Written::new("mdx:overview", "som|").names(), [""; 0]);
}

#[test]
fn a_block_offers_its_props_and_their_words() {
    assert_eq!(
        Written::new("mdx:overview", "<Apps | />").names(),
        ["hideStorage"]
    );
    let kind = Written::new("mdx:overview", "<Callout type=\"|\">a</Callout>");
    assert!(kind.has("warning"));
    let hover = Written::new("mdx:overview", "<Recent|Files />").shape();
    assert_eq!(hover.as_deref(), Some("<RecentFiles count />"));
}

#[test]
fn a_code_sample_gets_no_help() {
    assert_eq!(
        Written::new("mdx:overview", "```\n<|\n```").names(),
        [""; 0]
    );
    assert_eq!(
        Written::new("mdx:overview", "Write `<|` here").names(),
        [""; 0]
    );
}

#[test]
fn a_page_file_is_marked_where_drawing_it_fails() {
    let flaws = |text: &str| {
        let page = PageFile::new("overview", String::from(text));
        let place = page.place();
        let marks = page.flaws().into_iter().map(|flaw| {
            let range = place.byte(flaw.range().start)..place.byte(flaw.range().end);
            String::from(&text[range])
        });
        marks.collect::<Vec<String>>()
    };
    assert_eq!(flaws("# é\n\n<Apps />\n"), [""; 0]);
    assert_eq!(flaws("# é\n\n<Disk />\n"), ["<Disk />"]);
    assert_eq!(flaws("a\n\n<Callout>\nb\n"), ["b"]);
    assert_eq!(
        PageFile::new("nowhere", String::from("<Disk />")).flaws(),
        []
    );
}
