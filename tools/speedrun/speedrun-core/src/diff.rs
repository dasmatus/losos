use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// One line of a text diff. Context lines are included so the CLI can
/// print a readable hunk instead of a bare +/- stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineDiff {
    Same(String),
    Del(String),
    Add(String),
}

/// Bytes as text or not.
pub trait Binary {
    /// A NUL in the first 8 KiB, git's own test.
    fn is_binary(&self) -> bool;
}

impl Binary for [u8] {
    fn is_binary(&self) -> bool {
        self[..self.len().min(8192)].contains(&0)
    }
}

/// A line diff between two texts.
pub trait TextDiff {
    /// Line diff by longest common subsequence, over the middle left
    /// once the common prefix and suffix are trimmed.
    fn diff_text(&self, new: &str) -> Vec<LineDiff>;
}

impl TextDiff for str {
    fn diff_text(&self, new: &str) -> Vec<LineDiff> {
        let a: Vec<&str> = self.lines().collect();
        let b: Vec<&str> = new.lines().collect();
        let mut out = Vec::new();
        let mut pre = 0;
        while pre < a.len() && pre < b.len() && a[pre] == b[pre] {
            out.push(LineDiff::Same(a[pre].to_string()));
            pre += 1;
        }
        let (mut a_end, mut b_end) = (a.len(), b.len());
        let mut suffix: Vec<LineDiff> = Vec::new();
        while a_end > pre && b_end > pre && a[a_end - 1] == b[b_end - 1] {
            a_end -= 1;
            b_end -= 1;
            suffix.push(LineDiff::Same(a[a_end].to_string()));
        }
        suffix.reverse();
        let mid_a = &a[pre..a_end];
        let mid_b = &b[pre..b_end];
        // Walk the LCS pairs emitting deletions and insertions between
        // successive matches.
        let pairs = mid_a.lcs_pairs(mid_b);
        let (mut ai, mut bi) = (0usize, 0usize);
        for (mi, mj) in pairs {
            while ai < mi {
                out.push(LineDiff::Del(mid_a[ai].to_string()));
                ai += 1;
            }
            while bi < mj {
                out.push(LineDiff::Add(mid_b[bi].to_string()));
                bi += 1;
            }
            out.push(LineDiff::Same(mid_a[mi].to_string()));
            ai = mi + 1;
            bi = mj + 1;
        }
        while ai < mid_a.len() {
            out.push(LineDiff::Del(mid_a[ai].to_string()));
            ai += 1;
        }
        while bi < mid_b.len() {
            out.push(LineDiff::Add(mid_b[bi].to_string()));
            bi += 1;
        }
        out.extend(suffix);
        out
    }
}

/// Longest common subsequence matches between two sequences.
pub(crate) trait Lcs<T> {
    /// Matching index pairs by DP; shared with `merge` so a diff and
    /// a merge of the same text agree on where the edits are.
    fn lcs_pairs(&self, b: &[T]) -> Vec<(usize, usize)>;
}

impl<T: PartialEq> Lcs<T> for [T] {
    fn lcs_pairs(&self, other: &[T]) -> Vec<(usize, usize)> {
        let (rows, cols) = (self.len(), other.len());
        if rows == 0 || cols == 0 {
            return Vec::new();
        }
        let mut dp = alloc::vec![0u32; (rows + 1) * (cols + 1)];
        let width = cols + 1;
        for row in 1..=rows {
            for col in 1..=cols {
                dp[row * width + col] = if self[row - 1] == other[col - 1] {
                    dp[(row - 1) * width + col - 1] + 1
                } else {
                    dp[(row - 1) * width + col].max(dp[row * width + col - 1])
                };
            }
        }
        let mut pairs = Vec::new();
        let (mut row, mut col) = (rows, cols);
        while row > 0 && col > 0 {
            if self[row - 1] == other[col - 1] {
                pairs.push((row - 1, col - 1));
                row -= 1;
                col -= 1;
            } else if dp[(row - 1) * width + col] >= dp[row * width + col - 1] {
                row -= 1;
            } else {
                col -= 1;
            }
        }
        pairs.reverse();
        pairs
    }
}
