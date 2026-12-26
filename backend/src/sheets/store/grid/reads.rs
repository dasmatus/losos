//! Which rows a formula reads.

use losos_sheets_core::Expr;

/// The rows a formula names, found before it is evaluated.
#[derive(Default)]
pub(super) struct Reads {
    /// How often it reads its own row.
    pub(super) own: u64,
    /// The first and last row number of each reference to another row.
    pub(super) others: Vec<(u64, u64)>,
}

impl Reads {
    /// Walks the parsed formula, whose size the parser already bounds.
    pub(super) fn of(formula: &Expr) -> Self {
        let mut reads = Self::default();
        let mut waiting = vec![formula];
        while let Some(expr) = waiting.pop() {
            match expr {
                Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) => {}
                Expr::Cell { row: None, .. } => reads.own += 1,
                Expr::Cell { row: Some(row), .. } => {
                    reads.others.push((*row as u64, *row as u64));
                }
                Expr::Range { from, to, .. } => reads.others.push((*from as u64, *to as u64)),
                Expr::Unary(_, inner) => waiting.push(inner),
                Expr::Binary(_, left, right) => waiting.extend([&**left, &**right]),
                Expr::Call(_, args) => waiting.extend(args),
            }
        }
        reads
    }

    /// Where those rows are in `numbers`, which is in order: runs of places
    /// that neither overlap nor repeat.
    pub(super) fn places(&self, numbers: &[u64]) -> Vec<(usize, usize)> {
        let mut runs: Vec<(usize, usize)> = self
            .others
            .iter()
            .map(|&(from, to)| {
                (
                    numbers.partition_point(|&number| number < from),
                    numbers.partition_point(|&number| number <= to),
                )
            })
            .filter(|(start, end)| start < end)
            .collect();
        runs.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::with_capacity(runs.len());
        for (start, end) in runs {
            match merged.last_mut() {
                Some(last) if start <= last.1 => last.1 = last.1.max(end),
                _ => merged.push((start, end)),
            }
        }
        merged
    }
}
