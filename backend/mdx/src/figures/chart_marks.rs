//! The marks of a drawn `<Chart>` (`chart.rs` writes the rest): bars,
//! lines with their dots and areas, and the slices of a pie or ring, each
//! with a `<title>` naming its label and value.

use super::chart_data::{Axis, Data};
use crate::render::Writer;

/// The drawing area of a bar, line or area chart, in the SVG's units.
pub(super) struct Frame {
    pub(super) left: f64,
    pub(super) right: f64,
    top: f64,
    bottom: f64,
}

impl Frame {
    /// The frame inside the 320 by 180 view box, room left for labels.
    pub(super) fn new() -> Frame {
        Frame {
            left: 34.0,
            right: 314.0,
            top: 8.0,
            bottom: 156.0,
        }
    }

    /// The height of `v` on `axis`.
    pub(super) fn y(&self, axis: &Axis, v: f64) -> f64 {
        self.bottom - axis.at(v) * (self.bottom - self.top)
    }

    /// The width of one entry's slot.
    pub(super) fn slot(&self, entries: usize) -> f64 {
        (self.right - self.left) / f64::from(u32::try_from(entries.max(1)).unwrap_or(1))
    }

    /// The middle of entry `i`'s slot.
    pub(super) fn x(&self, entries: usize, i: usize) -> f64 {
        self.left + self.slot(entries) * (f64::from(u32::try_from(i).unwrap_or(0)) + 0.5)
    }
}

impl Writer<'_> {
    /// One `<title>` a mark carries: the label and its value.
    fn chart_tip(&mut self, label: &str, v: f64) {
        self.raw("<title>");
        self.text(&format!("{label}: {}", Axis::number(v)));
        self.raw("</title>");
    }

    /// Bars, side by side within each entry's slot.
    pub(super) fn chart_bars(&mut self, frame: &Frame, axis: &Axis, data: &Data) {
        let n = data.labels.len();
        let series = data.series();
        let slot = frame.slot(n);
        let width = slot * 0.7 / f64::from(u32::try_from(series).unwrap_or(1));
        let base = frame.y(axis, 0.0);
        for (i, row) in data.rows.iter().enumerate() {
            let start = frame.x(n, i) - slot * 0.35;
            for (s, v) in row.iter().enumerate() {
                let x = start + width * f64::from(u32::try_from(s).unwrap_or(0));
                let y = frame.y(axis, *v);
                let (top, height) = (y.min(base), (y - base).abs());
                let sign = if *v < 0.0 { " mdx-chart-neg" } else { "" };
                self.raw(&format!(
                    "<rect class=\"mdx-chart-bar mdx-chart-s{}{sign}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\">",
                    s + 1,
                    Axis::number(x + width * 0.08),
                    Axis::number(top),
                    Axis::number(width * 0.84),
                    Axis::number(height),
                ));
                self.chart_tip(&data.labels[i], *v);
                self.raw("</rect>");
            }
        }
    }

    /// A line per series, with the area under it filled for an area chart
    /// and a dot on each value.
    pub(super) fn chart_lines(&mut self, area: bool, frame: &Frame, axis: &Axis, data: &Data) {
        let n = data.labels.len();
        for s in 0..data.series() {
            let points: Vec<(String, String)> = data
                .rows
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    (
                        Axis::number(frame.x(n, i)),
                        Axis::number(frame.y(axis, row[s])),
                    )
                })
                .collect();
            let line = points
                .iter()
                .map(|(x, y)| format!("{x} {y}"))
                .collect::<Vec<_>>()
                .join(" L ");
            let class = format!("mdx-chart-s{}", s + 1);
            if area {
                let base = Axis::number(frame.y(axis, 0.0));
                let (first, last) = (&points[0].0, &points[points.len() - 1].0);
                self.raw(&format!(
                    "<path class=\"mdx-chart-area {class}\" d=\"M {first} {base} L {line} L {last} {base} Z\"></path>"
                ));
            }
            self.raw(&format!(
                "<path class=\"mdx-chart-line {class}\" d=\"M {line}\" pathLength=\"1\"></path>"
            ));
            for (i, (x, y)) in points.iter().enumerate() {
                self.raw(&format!(
                    "<circle class=\"mdx-chart-dot {class}\" cx=\"{x}\" cy=\"{y}\" r=\"3\">"
                ));
                self.chart_tip(&data.labels[i], data.rows[i][s]);
                self.raw("</circle>");
            }
        }
    }

    /// A pie or donut of the first series: each slice a stroke along one
    /// circle, `pathLength` 100 so its dashes are percentages. Negative
    /// values count as nothing.
    pub(super) fn chart_slices(&mut self, donut: bool, data: &Data) {
        let total: f64 = data.rows.iter().map(|r| r[0].max(0.0)).sum();
        let (r, width) = if donut { ("58", "28") } else { ("36", "72") };
        self.raw("<g class=\"mdx-chart-marks\">");
        let mut start = 0.0;
        for (i, row) in data.rows.iter().enumerate() {
            let share = if total > 0.0 {
                row[0].max(0.0) / total * 100.0
            } else {
                0.0
            };
            self.raw(&format!(
                "<circle class=\"mdx-chart-slice mdx-chart-s{}\" cx=\"160\" cy=\"90\" r=\"{r}\" fill=\"none\" stroke-width=\"{width}\" pathLength=\"100\" stroke-dasharray=\"{} 100\" stroke-dashoffset=\"{}\" transform=\"rotate(-90 160 90)\">",
                i % 6 + 1,
                Axis::number(share),
                Axis::number(-start),
            ));
            self.chart_tip(&data.labels[i], row[0]);
            self.raw("</circle>");
            start += share;
        }
        self.raw("</g>");
    }
}
