// Gated like the panes' own tests: the TTY UI is not built for wasm32.
#![cfg(not(target_arch = "wasm32"))]

//! Adding a disk from the Storage pane: the list that failed to load says
//! so, and the prompt says that Enter erases.

use std::sync::Arc;

use crate::common::fixtures::{box_route, Fixture};
use losos::i18n::{self, Locale};
use losos::theme::{Mode, Theme};
use losos::tui::app::{App, Key};
use losos::tui::draw::draw;
use losos::tui::panes::PaneId;
use losos::vault::{HostKind, HostRecord};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use serde_json::{json, Value};

struct Storage {
    app: App,
    columns: u16,
}

impl Storage {
    fn open(route: fn(&str, &str, &Value) -> (u16, Value), columns: u16) -> Self {
        i18n::set_locale(Locale::En);
        let host = HostRecord::build()
            .url("https://mattbox.local".into())
            .kind(HostKind::Box)
            .fingerprint("3F2A9C1E0B7D44A1C2D3E4F5061728394A5B6C7D".into())
            .public_key(String::new())
            .token(String::new())
            .key_fingerprint("B".repeat(40))
            .tls_pin(None)
            .edge_url(None)
            .access_token(None)
            .refresh_token(None)
            .expires_at(None)
            .done();
        let mut app = App::new(host, Arc::new(Fixture::new(route)));
        app.boot();
        app.open_at(PaneId::Storage);
        app.settle();
        let mut storage = Storage { app, columns };
        storage.screen();
        storage
    }

    /// The box with a disk list that does not load.
    fn broken(method: &str, path: &str, body: &Value) -> (u16, Value) {
        if (method, path) == ("GET", "/api/storage/disks") {
            return (500, json!({ "error": "wipefs: permission denied" }));
        }
        box_route(method, path, body)
    }

    fn press(&mut self, keys: &[Key]) {
        for key in keys {
            self.app.key(*key);
            self.app.settle();
            self.screen();
        }
    }

    /// The screen once Enter was pressed on the blank disk's row.
    fn prompt(&mut self) -> String {
        let model = self.app.model(80);
        let rows = model.rows();
        let blank = rows
            .iter()
            .position(|row| *row.key() == "disk-vdb")
            .unwrap();
        self.press(&vec![Key::Char('j'); blank]);
        self.press(&[Key::Enter]);
        self.screen()
    }

    fn screen(&mut self) -> String {
        let area = Rect::new(0, 0, self.columns, 50);
        let mut buf = Buffer::empty(area);
        draw(&mut self.app, area, &mut buf, Theme::new(Mode::Dark, true));
        (area.top()..area.bottom())
            .map(|row| {
                (area.left()..area.right())
                    .map(|col| buf[(col, row)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[test]
fn a_disk_list_that_failed_to_load_says_so() {
    let mut storage = Storage::open(Storage::broken, 120);
    let text = storage.screen();
    assert!(text.contains("wipefs: permission denied"), "{text}");
}

#[test]
fn the_prompt_says_that_enter_erases_the_disk() {
    let mut storage = Storage::open(box_route, 120);
    let text = storage.prompt();
    assert!(text.contains("Enter erases the disk"), "{text}");
    assert!(!text.contains("draft"), "{text}");
}

#[test]
fn the_prompt_keeps_its_last_words_in_80_columns() {
    let mut storage = Storage::open(box_route, 80);
    let text = storage.prompt();
    assert!(text.contains("cancels."), "{text}");
}
