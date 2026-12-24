//! A frame as an HTML page, and that page shot in headless Chromium.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use losos::theme::{Theme, C};
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

use crate::{COLS, HEIGHT, ROWS, WIDTH};

/// One frame's page and its shot.
pub(crate) struct Page;

impl Page {
    fn css(colour: Color, fallback: (u8, u8, u8)) -> String {
        let (r, g, b) = match colour {
            Color::Rgb(r, g, b) => (r, g, b),
            _ => fallback,
        };
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    fn rgb_of(theme: Theme, role: C) -> (u8, u8, u8) {
        match theme.c(role) {
            Color::Rgb(r, g, b) => (r, g, b),
            _ => (0, 0, 0),
        }
    }

    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// The buffer as HTML. Half blocks are drawn as two-colour boxes: a font's
    /// block glyphs rarely fill the line box exactly, and the salmon would show
    /// seams between rows.
    fn page(buf: &Buffer, theme: Theme) -> String {
        let ground = Page::rgb_of(theme, C::Ground);
        let ink = Page::rgb_of(theme, C::Ink);
        let mut body = String::new();
        for y in 0..ROWS {
            body.push_str("<div class=\"l\">");
            let mut run = String::new();
            let mut style = String::new();
            let flush = |body: &mut String, run: &mut String, style: &str| {
                if !run.is_empty() {
                    let _ = write!(body, "<span style=\"{style}\">{}</span>", Page::escape(run));
                    run.clear();
                }
            };
            for x in 0..COLS {
                let cell = &buf[(x, y)];
                let fg = Page::css(cell.fg, ink);
                let bg = Page::css(cell.bg, ground);
                let symbol = cell.symbol();
                if matches!(symbol, "▀" | "▄" | "█") {
                    flush(&mut body, &mut run, &style);
                    let (top, bottom) = match symbol {
                        "▀" => (&fg, &bg),
                        "▄" => (&bg, &fg),
                        _ => (&fg, &fg),
                    };
                    let _ = write!(
                        body,
                        "<span class=\"b\" style=\"background:linear-gradient({top} 50%,{bottom} 50%)\"></span>"
                    );
                    continue;
                }
                let bold = if cell.modifier.contains(Modifier::BOLD) {
                    ";font-weight:700"
                } else {
                    ""
                };
                let this = format!("color:{fg};background:{bg}{bold}");
                if this != style {
                    flush(&mut body, &mut run, &style);
                    style = this;
                }
                run.push_str(if symbol.is_empty() { " " } else { symbol });
            }
            flush(&mut body, &mut run, &style);
            body.push_str("</div>");
        }
        let ground = Page::css(Color::Rgb(ground.0, ground.1, ground.2), ground);
        let ink = Page::css(Color::Rgb(ink.0, ink.1, ink.2), ink);
        format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><style>\
             html,body{{margin:0;background:{ground};}}\
             #t{{display:inline-block;padding:14px 16px;background:{ground};color:{ink};\
             font-family:\"DejaVu Sans Mono\",monospace;font-size:15px;font-variant-ligatures:none;}}\
             .l{{white-space:pre;height:18px;line-height:18px;overflow:hidden;}}\
             .b{{display:inline-block;width:1ch;height:18px;vertical-align:top;}}\
             </style></head><body><div id=\"t\">{body}</div></body></html>"
        )
    }

    /// Headless Chromium's page is shorter than the window it is given, so the
    /// window is taller than the terminal and the shot is cut to it.
    fn shoot(chromium: &str, html: &Path, png: &Path) -> bool {
        let ran = Command::new(chromium)
            .args([
                "--headless",
                "--no-sandbox",
                "--disable-gpu",
                "--hide-scrollbars",
                "--force-device-scale-factor=1",
                &format!("--window-size={WIDTH},{}", HEIGHT + 200),
                &format!("--screenshot={}", png.display()),
            ])
            .arg(format!("file://{}", html.display()))
            .output()
            .is_ok_and(|o| o.status.success() && png.exists());
        ran && Page::crop(png)
    }

    fn crop(path: &Path) -> bool {
        let Ok(file) = std::fs::File::open(path) else {
            return false;
        };
        let mut reader = png::Decoder::new(std::io::BufReader::new(file))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        let row = info.line_size;
        let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), WIDTH, HEIGHT);
        encoder.set_color(info.color_type);
        encoder.set_depth(info.bit_depth);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&pixels[..row * HEIGHT as usize])
            .unwrap();
        info.width == WIDTH && info.height >= HEIGHT
    }

    /// Write `frame` as `<dir>/<stem>.html` and shoot it; whether it was shot.
    pub(crate) fn write(
        chromium: &str,
        dir: &Path,
        stem: &str,
        frame: &Buffer,
        theme: Theme,
    ) -> bool {
        let html = dir.join(format!("{stem}.html"));
        std::fs::write(&html, Page::page(frame, theme)).unwrap();
        let png = dir.join(format!("{stem}.png"));
        if Page::shoot(chromium, &html, &png) {
            std::fs::remove_file(&html).unwrap();
            println!("screenshots: {}", png.display());
            true
        } else {
            println!("screenshots: {} (no Chromium to shoot it)", html.display());
            false
        }
    }
}
