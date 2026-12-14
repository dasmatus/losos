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

pub fn is_binary(data: &[u8]) -> bool {
    data[..data.len().min(8192)].contains(&0)
}

/// Line diff by longest common subsequence, with the common prefix
/// and suffix trimmed first so the quadratic part only ever covers
/// the region that actually changed. The LCS table is capped by the
/// caller-visible guard in `merge`; here the inputs are one file's
/// old and new text, printed by the CLI.
pub fn diff_text(old: &str, new: &str) -> Vec<LineDiff> {
    let a: Vec<&str> = old.lines().collect();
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
    let pairs = lcs_pairs(mid_a, mid_b);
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

/// LCS matches between two sequences, by DP over the trimmed middle.
/// Shared with `merge` (same trim, same tie-break) so a diff and a
/// merge of the same text can never disagree about where the edits are.
pub(crate) fn lcs_pairs<T: PartialEq>(a: &[T], b: &[T]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    if n == 0 || m == 0 {
        return Vec::new();
    }
    let mut dp = alloc::vec![0u32; (n + 1) * (m + 1)];
    let w = m + 1;
    for i in 1..=n {
        for j in 1..=m {
            dp[i * w + j] = if a[i - 1] == b[j - 1] {
                dp[(i - 1) * w + j - 1] + 1
            } else {
                dp[(i - 1) * w + j].max(dp[i * w + j - 1])
            };
        }
    }
    let mut pairs = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 && j > 0 {
        if a[i - 1] == b[j - 1] {
            pairs.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if dp[(i - 1) * w + j] >= dp[i * w + j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    pairs.reverse();
    pairs
}
