//! `<Chart>` written out: its numbers as inline SVG, so the page shows the
//! finished chart with no script, and the title as a numbered caption. A
//! page that runs script only animates what is already drawn. A chart
//! from a sheet (`src` without `data`) stays the sheet's address for
//! whoever shows the page to fill in.

use super::chart_data::{Axis, Data};
use super::chart_marks::Frame;
use crate::render::Writer;
use markdown::mdast::Node;
use std::collections::BTreeMap;

impl<'a> Writer<'a> {
    /// `<Chart>`: the drawn chart when it has `data`, the sheet's address
    /// when it has only `src`, and the title as a numbered caption.
    pub(crate) fn chart(&mut self, node: &'a Node, props: &BTreeMap<String, String>) {
        let entry = self.figures.at(node).cloned();
        self.taken(node, entry.as_ref());
        let kind = props.get("type").cloned().unwrap_or_else(|| "bar".into());
        let data = props.get("data").map(|d| Data::read(d));
        let mut attrs = vec![("class", "mdx-chart".to_string())];
        match (props.get("src"), &data) {
            (Some(src), _) => {
                let href = self.href(node, src, true);
                attrs.push(("data-src", href));
            }
            (None, None) => self.problem(node, "<Chart> needs data or a src"),
            (None, Some(_)) => {}
        }
        attrs.push(("data-type", kind.clone()));
        if let Some(r) = props.get("range") {
            attrs.push(("data-range", r.clone()));
        }
        if let Some(e) = &entry {
            attrs.push(("id", e.id.clone()));
        }
        self.open("figure", node, &attrs);
        match data {
            Some(Ok(d)) => {
                let title = props.get("title").map_or("", String::as_str);
                self.chart_svg(&kind, &d, title);
                let names = props.get("series").map_or("", String::as_str);
                self.chart_legend(&kind, &d, names);
            }
            Some(Err(why)) => self.problem(node, why.message()),
            None => {}
        }
        if let Some(t) = props.get("title") {
            self.caption(
                "figcaption",
                entry.as_ref(),
                &super::write::Caption::Text(t),
            );
        }
        self.close("figure");
    }

    /// The SVG itself: a grid and value labels, then the marks, then the
    /// entries' labels; a pie or donut is its slices alone.
    fn chart_svg(&mut self, kind: &str, data: &Data, title: &str) {
        self.raw(
            "<svg class=\"mdx-chart-plot\" viewBox=\"0 0 320 180\" role=\"img\" aria-label=\"",
        );
        self.text(title);
        self.raw("\">");
        if matches!(kind, "pie" | "donut") {
            self.chart_slices(kind == "donut", data);
        } else {
            let frame = Frame::new();
            let axis = data.axis();
            self.raw("<g class=\"mdx-chart-grid\">");
            for t in axis.ticks() {
                let y = Axis::number(frame.y(&axis, t));
                let (l, r) = (Axis::number(frame.left), Axis::number(frame.right));
                self.raw(&format!(
                    "<line x1=\"{l}\" y1=\"{y}\" x2=\"{r}\" y2=\"{y}\"></line>"
                ));
                let x = Axis::number(frame.left - 4.0);
                let ty = Axis::number(frame.y(&axis, t) + 3.0);
                self.raw(&format!("<text x=\"{x}\" y=\"{ty}\" text-anchor=\"end\">"));
                self.text(&Axis::number(t));
                self.raw("</text>");
            }
            self.raw("</g><g class=\"mdx-chart-marks\">");
            if kind == "bar" {
                self.chart_bars(&frame, &axis, data);
            } else {
                self.chart_lines(kind == "area", &frame, &axis, data);
            }
            self.raw("</g><g class=\"mdx-chart-labels\">");
            let n = data.labels.len();
            for (i, label) in data.labels.iter().enumerate() {
                let x = Axis::number(frame.x(n, i));
                self.raw(&format!(
                    "<text x=\"{x}\" y=\"172\" text-anchor=\"middle\">"
                ));
                self.text(label);
                self.raw("</text>");
            }
            self.raw("</g>");
        }
        self.raw("</svg>");
    }

    /// The key: the series' names when there are any, a pie's labels.
    fn chart_legend(&mut self, kind: &str, data: &Data, names: &str) {
        let keys: Vec<&str> = if matches!(kind, "pie" | "donut") {
            data.labels.iter().map(String::as_str).collect()
        } else {
            names
                .split(';')
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .collect()
        };
        if keys.is_empty() {
            return;
        }
        self.raw("<ul class=\"mdx-chart-legend\">");
        for (i, k) in keys.iter().enumerate() {
            self.raw(&format!("<li class=\"mdx-chart-s{}\">", i % 6 + 1));
            self.text(k);
            self.raw("</li>");
        }
        self.raw("</ul>");
    }
}
