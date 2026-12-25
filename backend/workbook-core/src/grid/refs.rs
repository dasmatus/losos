//! Which rows of a grid a formula names, and where they are.

use alloc::vec::Vec;

/// The rows a formula names, found before it is evaluated.
#[derive(Default)]
pub struct RowRefs {
    /// How often it reads its own row.
    pub own: u64,
    /// The first and last row number of each reference to another row.
    pub others: Vec<(u64, u64)>,
}

impl RowRefs {
    /// Where those rows are in `numbers`, which is in order: runs of places
    /// that neither overlap nor repeat.
    #[must_use]
    pub fn places(&self, numbers: &[u64]) -> Vec<(usize, usize)> {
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

#[cfg(test)]
mod tests {
    use super::RowRefs;
    use alloc::vec::Vec;

    #[test]
    fn places_neither_overlap_nor_repeat() {
        let numbers: Vec<u64> = (1..=100).filter(|number| number % 2 == 0).collect();
        let others = [(8, 9), (2, 5), (4, 6), (300, 400)].into();
        let refs = RowRefs { own: 0, others };
        assert_eq!(refs.places(&numbers), [(0, 4)]);
    }
}
