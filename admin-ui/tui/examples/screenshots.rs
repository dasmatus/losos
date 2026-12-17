// Gated: the shots draw the TTY UI tree (src/tui), which the wasm32 build
// gates out; an emptied bin target still wants a main, so no_main stands in.
#![cfg_attr(target_arch = "wasm32", no_main)]
#![cfg(not(target_arch = "wasm32"))]

//! The PNGs in .github/screenshots/tui/: each screen drawn at 120x36 over
//! the test fixtures, in truecolour, written as HTML and shot in headless
//! Chromium with a monospace font. Dark and light for each.
//!
//! ```sh
//! cargo run --example screenshots                   # into .github/screenshots/tui/after
//! LOSOS_SHOTS=<dir> cargo run --example screenshots # somewhere else
//! LOSOS_CHROMIUM=<path> cargo run --example screenshots
//! ```
//!
//! Without a Chromium that starts, the HTML pages are left in the folder.

#[path = "../tests/suite/common/fixtures.rs"]
mod fixtures;
#[path = "shots/no_edge.rs"]
mod no_edge;
#[path = "shots/page.rs"]
mod page;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fixtures::{box_route, box_route_found_lan, box_route_searching, edge_route, Fixture};
use losos::computer::Computer;
use losos::i18n::{set_locale, Locale};
use losos::keychain::MemoryKeychain;
use losos::theme::{Mode, Theme};
use losos::tui::app::{App, Key};
use losos::tui::draw::draw;
use losos::tui::login::SignIn;
use losos::tui::panes::PaneId;
use losos::vault::{HostKind, HostRecord};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

const COLS: u16 = 120;
const ROWS: u16 = 36;
/// `DejaVu` Sans Mono at 15px is 9.03px wide; 18px rows; 14px and 16px of
/// padding. The window is the terminal and nothing else.
const WIDTH: u32 = 1116;
const HEIGHT: u32 = 676;

type FixtureRoute = fn(&str, &str, &serde_json::Value) -> (u16, serde_json::Value);

/// The shots: each screen's frame, and the files they are written to.
struct Shots;

impl Shots {
    fn host(kind: HostKind) -> HostRecord {
        let (url, fingerprint) = match kind {
            HostKind::Box => (
                "https://mattbox.local",
                "3F2A9C1E0B7D44A1C2D3E4F5061728394A5B6C7D",
            ),
            HostKind::Edge => (
                "https://register.losos.dasmat.us",
                "C07A55E2918B4DF06A3C1B7E92D4F8A0613E5B29",
            ),
        };
        HostRecord {
            url: url.into(),
            kind,
            fingerprint: fingerprint.into(),
            public_key: String::new(),
            token: String::new(),
            key_fingerprint: "8E41D07CB2A95F3361C0E7AD4B19F2C805D6A3E7".into(),
            tls_pin: None,
            edge_url: None,
            access_token: None,
            refresh_token: None,
            expires_at: None,
        }
    }

    fn app_frame(kind: HostKind, pane: PaneId, keys: &[Key], theme: Theme) -> Buffer {
        let route = match kind {
            HostKind::Box => box_route,
            HostKind::Edge => edge_route,
        };
        Shots::app_frame_on(kind, route, pane, keys, theme)
    }

    fn app_frame_route(route: FixtureRoute, pane: PaneId, theme: Theme) -> Buffer {
        Shots::app_frame_on(HostKind::Box, route, pane, &[], theme)
    }

    fn app_frame_on(
        kind: HostKind,
        route: FixtureRoute,
        pane: PaneId,
        keys: &[Key],
        theme: Theme,
    ) -> Buffer {
        let mut app = App::new(Shots::host(kind), Arc::new(Fixture::new(route)))
            .with_computer(Shots::computer());
        app.boot();
        app.now = Some(1_791_960_021.0);
        app.open_at(pane);
        app.settle();
        let area = Rect::new(0, 0, COLS, ROWS);
        let mut buf = Buffer::empty(area);
        draw(&mut app, area, &mut buf, theme);
        for key in keys {
            app.key(*key);
            app.settle();
            buf = Buffer::empty(area);
            draw(&mut app, area, &mut buf, theme);
        }
        buf
    }

    /// The computer the screen runs on: a keychain in memory and a config
    /// folder of its own, so a setup touches nothing real.
    fn computer() -> Computer {
        let dir = std::env::temp_dir().join("losos-screenshots");
        let mut env = std::collections::HashMap::new();
        env.insert("XDG_CONFIG_HOME".to_string(), dir.display().to_string());
        env.insert("LOSOS_DEVICE".to_string(), "matus-laptop".to_string());
        Computer {
            keychain: Arc::new(MemoryKeychain::new()),
            env,
        }
    }

    fn login_frame(theme: Theme) -> Buffer {
        let login = SignIn::new(
            "https://mattbox.local".into(),
            "https://mattbox.local/auth/consent/openid/device-authorization?user_code=WDJBMJHT"
                .into(),
            "WDJBMJHT".into(),
        );
        let area = Rect::new(0, 0, COLS, ROWS);
        let mut buf = Buffer::empty(area);
        login.draw(area, &mut buf, theme);
        buf
    }

    /// A pane as it opens, nothing pressed.
    fn pane(name: &'static str, kind: HostKind, id: PaneId) -> Shot {
        (name, Box::new(move |t| Shots::app_frame(kind, id, &[], t)))
    }

    /// Every pane shot, by name.
    fn shots() -> Vec<Shot> {
        let j = |n: usize| vec![Key::Char('j'); n];
        vec![
            ("login", Box::new(Shots::login_frame)),
            Shots::pane("overview", HostKind::Box, PaneId::Overview),
            Shots::pane("storage", HostKind::Box, PaneId::Storage),
            Shots::pane("apps", HostKind::Box, PaneId::Apps),
            // A change waiting in the Apply bar.
            (
                "security",
                Box::new(|t| {
                    Shots::app_frame(
                        HostKind::Box,
                        PaneId::Security,
                        &[Key::Char('j'), Key::Enter],
                        t,
                    )
                }),
            ),
            Shots::pane("advanced", HostKind::Box, PaneId::Advanced),
            // Down to the opt-ins, so the tenants table is in view.
            (
                "edge-overview",
                Box::new(move |t| Shots::app_frame(HostKind::Edge, PaneId::EdgeOverview, &j(8), t)),
            ),
            Shots::pane("edge-secrets", HostKind::Edge, PaneId::EdgeSecrets),
            Shots::pane("about", HostKind::Box, PaneId::About),
            Shots::pane("mesh", HostKind::Box, PaneId::Mesh),
            (
                "mesh-none",
                Box::new(|t| Shots::app_frame_route(no_edge::NoEdge::route, PaneId::Mesh, t)),
            ),
            (
                "mesh-edgeless",
                Box::new(|t| Shots::app_frame_route(fixtures::box_route_edgeless, PaneId::Mesh, t)),
            ),
            Shots::pane("computer", HostKind::Box, PaneId::Computer),
            // The password asked for, then LosOS Cloud set up with it.
            (
                "computer-password",
                Box::new(|t| {
                    let mut keys = vec![Key::Enter];
                    keys.extend("Zqx-marmalade".chars().map(Key::Char));
                    Shots::app_frame(HostKind::Box, PaneId::Computer, &keys, t)
                }),
            ),
            (
                "computer-done",
                Box::new(|t| {
                    let mut keys = vec![Key::Enter];
                    keys.extend("Zqx-marmalade".chars().map(Key::Char));
                    keys.push(Key::Enter);
                    Shots::app_frame(HostKind::Box, PaneId::Computer, &keys, t)
                }),
            ),
        ]
    }

    /// Write `frame` as `<dir>/<stem>.html` and shoot it; whether it was shot.
    fn write_shot(chromium: &str, dir: &Path, stem: &str, frame: &Buffer, theme: Theme) -> bool {
        let html = dir.join(format!("{stem}.html"));
        std::fs::write(&html, page::Page::page(frame, theme)).unwrap();
        let png = dir.join(format!("{stem}.png"));
        if page::Page::shoot(chromium, &html, &png) {
            std::fs::remove_file(&html).unwrap();
            println!("screenshots: {}", png.display());
            true
        } else {
            println!("screenshots: {} (no Chromium to shoot it)", html.display());
            false
        }
    }

    /// The panes, dark and light, the mesh ones in every language.
    fn pane_shots(chromium: &str, out: &Path) -> bool {
        let filter = std::env::var("LOSOS_SHOT_FILTER").unwrap_or_default();
        let mut shot_any = false;
        for (name, frame) in &Shots::shots() {
            if !filter.is_empty() && !name.contains(&filter) {
                continue;
            }
            let langs: &[(&str, Locale)] =
                if matches!(*name, "mesh" | "mesh-none" | "mesh-edgeless") {
                    &[("en", Locale::En), ("sk", Locale::Sk), ("de", Locale::De)]
                } else {
                    &[("en", Locale::En)]
                };
            for (lang, locale) in langs {
                set_locale(*locale);
                for (mode, word) in [(Mode::Dark, "dark"), (Mode::Light, "light")] {
                    let theme = Theme::new(mode, true);
                    let stem = if *lang == "en" {
                        format!("{name}-{word}")
                    } else {
                        format!("{name}-{lang}-{word}")
                    };
                    shot_any |= Shots::write_shot(chromium, out, &stem, &frame(theme), theme);
                }
            }
            set_locale(Locale::En);
        }
        shot_any
    }

    /// The Connect screen while it searches the LAN and once it found a box.
    fn discovery_shots(chromium: &str, mdns: &Path) -> bool {
        let theme = Theme::new(Mode::Dark, true);
        let discovery: [(&str, FixtureRoute); 3] = [
            ("tui-searching", box_route_searching),
            ("tui-found", box_route_found_lan),
            ("tui-list", box_route_found_lan),
        ];
        let mut shot_any = false;
        for (name, route) in discovery {
            for locale in Locale::ALL {
                set_locale(locale);
                let frame = Shots::app_frame_route(route, PaneId::Mesh, theme);
                let stem = format!("{name}-{}", locale.code());
                shot_any |= Shots::write_shot(chromium, mdns, &stem, &frame, theme);
            }
        }
        set_locale(Locale::En);
        shot_any
    }
}

type Shot = (&'static str, Box<dyn Fn(Theme) -> Buffer>);

fn main() {
    set_locale(Locale::En);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = std::env::var("LOSOS_SHOTS").map_or_else(
        |_| root.join(".github/screenshots/tui/after"),
        PathBuf::from,
    );
    let chromium = std::env::var("LOSOS_CHROMIUM")
        .unwrap_or_else(|_| "/opt/pw-browsers/chromium-1194/chrome-linux/chrome".into());
    std::fs::create_dir_all(&out).unwrap();
    let mdns = std::env::var("LOSOS_MDNS_SHOTS").map_or_else(
        |_| root.join(".github/screenshots/mdns-discovery/after"),
        PathBuf::from,
    );
    std::fs::create_dir_all(&mdns).unwrap();
    let panes = Shots::pane_shots(&chromium, &out);
    if !(Shots::discovery_shots(&chromium, &mdns) || panes) {
        eprintln!(
            "screenshots: {chromium} did not start; the HTML pages are in {}",
            out.display()
        );
    }
}
