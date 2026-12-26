//! The wipe between two steps (screens/wizard/cells.ts), as one drawing.

use alloc::string::{String, ToString};
use alloc::{format, vec};
use core::fmt::Write as _;
use losos_page::html::{el, Html};

/// The cells of the wipe: enough of them for a window 2576 by 1456.
enum Wipe {
    Cell = 56,
    Columns = 46,
    Rows = 26,
    /// How many moments they go in.
    Beats = 8,
}

pub(super) struct Cells;

impl Cells {
    /// The second half of cells.ts's wipe: the window is full of cells, and
    /// they clear from the foot up.
    pub(super) fn wipe() -> Html {
        let (columns, rows) = (Wipe::Columns as u32, Wipe::Rows as u32);
        let mut beats = vec![String::new(); Wipe::Beats as usize];
        for column in 0..columns {
            for row in 0..rows {
                let raw = (f64::from(column + 3) * 127.1 + f64::from(row + 9) * 311.7).sin();
                let noise = (raw * 43_758.545_3).rem_euclid(1.0);
                let late = noise * 0.4 + (1.0 - f64::from(row) / f64::from(rows)) * 0.6;
                let beat = (1..Wipe::Beats as u32)
                    .take_while(|beat| f64::from(*beat) / f64::from(Wipe::Beats as u32) <= late)
                    .count();
                if let Some(path) = beats.get_mut(beat) {
                    let _ = write!(path, "M{column} {row}h1v1h-1z");
                }
            }
        }
        el("svg")
            .attr("aria-hidden", "true")
            .attr("class", "wizard-wipe wizard-cells")
            .attr("width", &(columns * Wipe::Cell as u32).to_string())
            .attr("height", &(rows * Wipe::Cell as u32).to_string())
            .attr("viewBox", &format!("0 0 {columns} {rows}"))
            .attr("fill", "currentColor")
            .children(beats.iter().map(|path| el("path").attr("d", path)))
            .into()
    }
}
