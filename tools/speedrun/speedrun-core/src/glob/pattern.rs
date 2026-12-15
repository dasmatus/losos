//! Matching one glob or ignore pattern against a path.

pub(crate) trait GlobBytes {
    /// Wildcard match where `*` crosses any character (including `/`)
    /// and `?` matches one. Deliberately the whole glob language: the
    /// snapshot walker uses it for `.speedrunignore` lines and nothing
    /// fancier is worth the bytes. Iterative two-pointer scan with
    /// single-star backtracking, so pathological patterns stay linear.
    fn glob_bytes(&self, t: &[u8]) -> bool;
}

impl GlobBytes for [u8] {
    fn glob_bytes(&self, t: &[u8]) -> bool {
        let (mut pi, mut ti) = (0usize, 0usize);
        let (mut star, mut retry) = (usize::MAX, 0usize);
        while ti < t.len() {
            if pi < self.len() && (self[pi] == b'?' || self[pi] == t[ti]) {
                pi += 1;
                ti += 1;
            } else if pi < self.len() && self[pi] == b'*' {
                star = pi;
                retry = ti;
                pi += 1;
            } else if star != usize::MAX {
                pi = star + 1;
                retry += 1;
                ti = retry;
            } else {
                return false;
            }
        }
        while pi < self.len() && self[pi] == b'*' {
            pi += 1;
        }
        pi == self.len()
    }
}

pub trait Glob {
    fn glob_match(&self, text: &str) -> bool;

    /// Does an ignore pattern cover `rel_path` (slash separated, relative
    /// to the tree root)? A pattern without `/` matches any single path
    /// component at any depth, mirroring `.gitignore`; a pattern with
    /// `/` is anchored at the root; a trailing `/` matches directories
    /// and everything under them.
    fn matches_ignore(&self, rel_path: &str) -> bool;
}

impl Glob for str {
    fn glob_match(&self, text: &str) -> bool {
        // Literal fast path, then an allocation-free byte path for the
        // ASCII case (byte == char there, so semantics are identical);
        // the Vec<char> fallback below serves only non-ASCII `?`/`*`.
        if !self.contains(['*', '?']) {
            return self == text;
        }
        if self.is_ascii() && text.is_ascii() {
            return self.as_bytes().glob_bytes(text.as_bytes());
        }
        let p: alloc::vec::Vec<char> = self.chars().collect();
        let t: alloc::vec::Vec<char> = text.chars().collect();
        let (mut pi, mut ti) = (0usize, 0usize);
        let (mut star, mut retry) = (usize::MAX, 0usize);
        while ti < t.len() {
            if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
                pi += 1;
                ti += 1;
            } else if pi < p.len() && p[pi] == '*' {
                star = pi;
                retry = ti;
                pi += 1;
            } else if star != usize::MAX {
                pi = star + 1;
                retry += 1;
                ti = retry;
            } else {
                return false;
            }
        }
        while pi < p.len() && p[pi] == '*' {
            pi += 1;
        }
        pi == p.len()
    }

    fn matches_ignore(&self, rel_path: &str) -> bool {
        let pat = self.trim();
        if pat.is_empty() || pat.starts_with('#') {
            return false;
        }
        let pat = pat.strip_suffix('/').unwrap_or(pat);
        if !pat.contains('/') {
            return rel_path.split('/').any(|c| pat.glob_match(c));
        }
        let pat = pat.strip_prefix('/').unwrap_or(pat);
        if pat.glob_match(rel_path) {
            return true;
        }
        // `foo/bar` also ignores everything under a matched directory.
        // Slice prefixes of the path itself instead of building them.
        let mut end = 0usize;
        for part in rel_path.split('/') {
            end += part.len();
            if pat.glob_match(&rel_path[..end]) {
                return true;
            }
            end += 1;
        }
        false
    }
}
