//! What a note says about itself, read from its Markdown: its properties
//! (the front matter), its tags and the links it makes. The reading is
//! `losos_cloud_core::notes::scan`.
//!
//! The web app renders the note and decides which note a link means
//! (`admin-ui/app/src/notes/links.ts`); the box only lists, so the graph,
//! backlinks and tag counts can be drawn without every note's text going
//! to the browser.

pub use losos_cloud_core::notes::scan::{Link, Scanned};
