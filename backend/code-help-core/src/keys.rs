//! The keys of every description help is given with.

use alloc::{string::String, vec::Vec};

use crate::api::{Api, Frame};
use crate::page::PageHelp;

/// Their words are the web UI's, `src/i18n/code-help-*.ts`.
#[derive(Debug, Clone, Copy)]
pub enum Keys {}

impl Keys {
    #[must_use]
    pub fn all() -> Vec<String> {
        let frames = [Frame::Widget, Frame::App, Frame::Expression].into_iter();
        let mut keys: Vec<String> = frames.flat_map(|frame| Api::new(frame).keys()).collect();
        keys.extend(PageHelp::keys());
        let flaws = ["member", "name", "reading", "file", "choice", "prop"].into_iter();
        keys.extend(flaws.map(|flaw| alloc::format!("codeHelp.flaw.{flaw}")));
        keys.extend(["codeHelp.m", "codeHelp.it"].map(String::from));
        keys.sort_unstable();
        keys.dedup();
        keys
    }
}
