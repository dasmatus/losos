//! A `<Chart>`'s numbers: the `data` prop read into labels and series,
//! and the value axis they are drawn against. `data` is plain text, one
//! entry per label: `Jan: 4; Feb: 7.5; Mar: 5`, or several values per
//! label for several series (`Jan: 4 6; Feb: 7 3`). A decimal comma reads
//! like a point, so `7,5` is seven and a half.

/// The data, read: a label per entry and the same number of values in
/// each.
#[derive(Debug, PartialEq)]
pub(super) struct Data {
    pub labels: Vec<String>,
    /// `rows[entry][series]`.
    pub rows: Vec<Vec<f64>>,
}

/// Why `data` does not read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Empty,
    /// More than 64 entries or 6 series.
    TooMany,
    NoLabel(String),
    NotANumber(String),
    /// Entries with different numbers of values.
    Uneven,
}

impl Refusal {
    /// The problem as the page lists it.
    pub(super) fn message(&self) -> String {
        match self {
            Refusal::Empty => "<Chart>: data has no entries".into(),
            Refusal::TooMany => "<Chart>: data has more than 64 entries or 6 series".into(),
            Refusal::NoLabel(e) => format!("<Chart>: {e} needs a label and a colon"),
            Refusal::NotANumber(v) => format!("<Chart>: {v} is not a number"),
            Refusal::Uneven => "<Chart>: every entry needs as many values".into(),
        }
    }
}

impl Data {
    /// `data` read, or why it does not.
    pub(super) fn read(text: &str) -> Result<Data, Refusal> {
        let mut data = Data {
            labels: Vec::new(),
            rows: Vec::new(),
        };
        for entry in text
            .split([';', '\n'])
            .map(str::trim)
            .filter(|e| !e.is_empty())
        {
            let Some((label, values)) = entry.rsplit_once(':') else {
                return Err(Refusal::NoLabel(entry.to_string()));
            };
            let row = values
                .split_whitespace()
                .map(|v| {
                    v.replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .ok_or_else(|| Refusal::NotANumber(v.to_string()))
                })
                .collect::<Result<Vec<f64>, Refusal>>()?;
            if label.trim().is_empty() || row.is_empty() {
                return Err(Refusal::NoLabel(entry.to_string()));
            }
            if data.rows.first().is_some_and(|f| f.len() != row.len()) {
                return Err(Refusal::Uneven);
            }
            if data.rows.len() == 64 || row.len() > 6 {
                return Err(Refusal::TooMany);
            }
            data.labels.push(label.trim().to_string());
            data.rows.push(row);
        }
        if data.rows.is_empty() {
            return Err(Refusal::Empty);
        }
        Ok(data)
    }

    /// How many series each entry has.
    pub(super) fn series(&self) -> usize {
        self.rows.first().map_or(0, Vec::len)
    }

    /// The axis every value fits on, zero included.
    pub(super) fn axis(&self) -> Axis {
        let all = self.rows.iter().flatten().copied();
        let lo = all.clone().fold(0.0_f64, f64::min);
        let hi = all.fold(0.0_f64, f64::max);
        Axis::nice(lo, hi)
    }
}

/// A value axis: from `lo` to `hi` in round steps.
#[derive(Debug, PartialEq)]
pub(super) struct Axis {
    pub lo: f64,
    pub hi: f64,
    pub step: f64,
}

impl Axis {
    /// Round bounds around `lo..hi`, in about four steps of 1, 2 or 5
    /// times a power of ten.
    pub(super) fn nice(lo: f64, hi: f64) -> Axis {
        let hi = if hi > lo { hi } else { lo + 1.0 };
        let rough = (hi - lo) / 4.0;
        let power = 10f64.powf(rough.log10().floor());
        let step = [1.0, 2.0, 5.0, 10.0]
            .into_iter()
            .map(|m| m * power)
            .find(|s| *s >= rough)
            .unwrap_or(10.0 * power);
        Axis {
            lo: (lo / step).floor() * step,
            hi: (hi / step).ceil() * step,
            step,
        }
    }

    /// Where `v` falls, from 0 at `lo` to 1 at `hi`.
    pub(super) fn at(&self, v: f64) -> f64 {
        (v - self.lo) / (self.hi - self.lo)
    }

    /// The values the grid lines are drawn at, `lo` to `hi`.
    pub(super) fn ticks(&self) -> Vec<f64> {
        let mut out = Vec::new();
        let mut v = self.lo;
        while v <= self.hi + self.step / 2.0 && out.len() < 12 {
            out.push(if v.abs() < self.step / 1e6 { 0.0 } else { v });
            v += self.step;
        }
        out
    }

    /// A number as a label or an SVG coordinate: at most two decimals,
    /// none when it is whole.
    pub(super) fn number(v: f64) -> String {
        let s = format!("{v:.2}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        if s == "-0" {
            "0".into()
        } else {
            s.into()
        }
    }
}
