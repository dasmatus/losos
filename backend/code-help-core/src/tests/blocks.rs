//! A Markdown file gets help in its code blocks and nowhere else.

use alloc::{string::String, vec::Vec};

use losos_editor_core::Language;

use crate::{Blocks, BoxCode};

/// A file with a `|` where the cursor stands.
struct File {
    blocks: Blocks<BoxCode>,
    at: usize,
}

impl File {
    fn new(text: &str) -> File {
        let at = text.find('|').unwrap_or(text.len());
        File {
            blocks: Blocks::new(text.replacen('|', "", 1), BoxCode),
            at: text[..at].encode_utf16().count(),
        }
    }

    fn names(&self) -> Vec<String> {
        let offers = self.blocks.offers(self.at);
        let offers = offers.map_or_default(|offers| offers.offers().clone());
        offers.iter().map(|offer| offer.name().clone()).collect()
    }

    fn has(&self, name: &str) -> bool {
        self.names().iter().any(|other| other == name)
    }
}

#[test]
fn a_block_is_helped_in_its_own_language() {
    assert!(File::new("# Clock\n\n```js\nlosos.|\n```\n").has("metric"));
    assert!(File::new("```jsx\nconst [a, b] = useSt|\n```\n").has("useState"));
    assert!(File::new("- one\n\n  ```js\n  losos.|\n  ```\n").has("metric"));
    assert!(File::new("~~~~js\n~~~\nlosos.|").has("metric"));
}

#[test]
fn the_answer_stands_where_the_file_has_it() {
    let file = File::new("Žlté 🐟\n\n```js\nlosos.metric|\n```\n");
    let offers = file.blocks.offers(file.at).expect("offers");
    assert_eq!(offers.range().clone(), file.at - 6..file.at);
    let hover = file.blocks.hover(file.at - 1).expect("a hover");
    assert_eq!(hover.range().clone(), file.at - 6..file.at);
}

#[test]
fn ordinary_text_gets_nothing() {
    for text in [
        "losos.|",
        "```js\nlosos.metric\n```\nlosos.|",
        "`losos.|`",
        "[[|",
        "#|",
        "<|",
        "```python\nlosos.|\n```",
        "```\nlosos.|\n```",
        "> ```js\n> losos.|\n> ```",
        "---\nlosos.|\n---\n",
    ] {
        assert_eq!(File::new(text).names(), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn a_fence_offers_the_languages() {
    let names = ["css", "html", "js", "jsx"].map(String::from);
    assert_eq!(File::new("```|").names(), names);
    assert_eq!(File::new("Text\n\n```j|\n\n```\n").names(), names);
    assert_eq!(File::new("```js\n```|").names(), Vec::<String>::new());
}

#[test]
fn a_block_says_where_its_code_is() {
    let file = File::new("```CSS title\n|a {}\n```\n");
    let code = file.blocks.code(file.at);
    assert_eq!(code, Some((String::from("css"), 13..18)));
    assert_eq!(file.blocks.code(2), None);
    assert_eq!(File::new("```js").blocks.code(5), None);
}
