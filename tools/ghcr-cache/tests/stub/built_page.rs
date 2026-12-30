//! The stats page as its build leaves it, for a proxy under test.

use std::fs;

use losos_ghcr_cache::Page;

pub(crate) struct BuiltPage;

impl BuiltPage {
    /// Two files, one of them packed too, in a folder of their own.
    pub(crate) fn read(name: u16) -> Page {
        let folder = format!("{}/page-{name}", env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(format!("{folder}/assets")).expect("the page's folder");
        for (file, content) in [
            ("index.html", "the page"),
            ("assets/page-1.js", "plain"),
            ("assets/page-1.js.gz", "packed"),
        ] {
            fs::write(format!("{folder}/{file}"), content).expect("a file of the page");
        }
        Page::read(Some(&folder)).expect("the page")
    }
}
