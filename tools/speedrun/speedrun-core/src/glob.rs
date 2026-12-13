/// Wildcard match where `*` crosses any character (including `/`)
/// and `?` matches one. Deliberately the whole glob language: the
/// snapshot walker uses it for `.speedrunignore` lines and nothing
/// fancier is worth the bytes. Iterative two-pointer scan with
/// single-star backtracking, so pathological patterns stay linear.
fn glob_bytes(p: &[u8], t: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut retry) = (usize::MAX, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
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
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn glob_match(pattern: &str, text: &str) -> bool {
    // Literal fast path, then an allocation-free byte path for the
    // ASCII case (byte == char there, so semantics are identical);
    // the Vec<char> fallback below serves only non-ASCII `?`/`*`.
    if !pattern.contains(['*', '?']) {
        return pattern == text;
    }
    if pattern.is_ascii() && text.is_ascii() {
        return glob_bytes(pattern.as_bytes(), text.as_bytes());
    }
    let p: alloc::vec::Vec<char> = pattern.chars().collect();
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

/// Does an ignore pattern cover `rel_path` (slash separated, relative
/// to the tree root)? A pattern without `/` matches any single path
/// component at any depth, mirroring `.gitignore`; a pattern with
/// `/` is anchored at the root; a trailing `/` matches directories
/// and everything under them.
pub fn matches_ignore(pattern: &str, rel_path: &str) -> bool {
    let pat = pattern.trim();
    if pat.is_empty() || pat.starts_with('#') {
        return false;
    }
    let pat = pat.strip_suffix('/').unwrap_or(pat);
    if !pat.contains('/') {
        return rel_path.split('/').any(|c| glob_match(pat, c));
    }
    let pat = pat.strip_prefix('/').unwrap_or(pat);
    if glob_match(pat, rel_path) {
        return true;
    }
    // `foo/bar` also ignores everything under a matched directory.
    // Slice prefixes of the path itself instead of building them.
    let mut end = 0usize;
    for part in rel_path.split('/') {
        end += part.len();
        if glob_match(pat, &rel_path[..end]) {
            return true;
        }
        end += 1;
    }
    false
}

/// One component pattern (no `/`), sorted by the cheapest test.
enum Component {
    /// `*.rs`: one leading star and nothing else wild.
    Suffix(alloc::string::String),
    /// `build*`: one trailing star and nothing else wild.
    Prefix(alloc::string::String),
    Glob(alloc::string::String),
}

/// A set of ignore patterns compiled once, matching exactly what
/// `patterns.iter().any(|p| matches_ignore(p, path))` matches. The scan
/// asks it about every entry of the worktree; testing each pattern
/// against each path component one by one was most of a no-op status
/// on a tree with a long `.gitignore`. Here the path is split once,
/// literal names are one set lookup per component, `*.ext` and
/// `name*` are byte comparisons, and only the rest go through the glob.
pub struct IgnoreSet {
    literal: alloc::collections::BTreeSet<alloc::string::String>,
    components: alloc::vec::Vec<Component>,
    /// `**/name`: `name` as any component but the first (the glob
    /// needs a `/` before it).
    deep: alloc::collections::BTreeSet<alloc::string::String>,
    anchored: alloc::vec::Vec<Anchored>,
}

/// A pattern with a `/`, matched against the path and each of its
/// directory prefixes.
enum Anchored {
    /// No wildcard: the path is it, or lies under it.
    Literal(alloc::string::String),
    /// `head` is the literal text before the first wildcard: a path
    /// that does not start with it has no prefix the glob can match.
    Glob {
        pat: alloc::string::String,
        head: alloc::string::String,
    },
}

impl IgnoreSet {
    pub fn new<S: AsRef<str>>(patterns: &[S]) -> IgnoreSet {
        use alloc::string::ToString;
        let mut set = IgnoreSet {
            literal: alloc::collections::BTreeSet::new(),
            components: alloc::vec::Vec::new(),
            deep: alloc::collections::BTreeSet::new(),
            anchored: alloc::vec::Vec::new(),
        };
        for raw in patterns {
            let pat = raw.as_ref().trim();
            if pat.is_empty() || pat.starts_with('#') {
                continue;
            }
            let pat = pat.strip_suffix('/').unwrap_or(pat);
            let wild = |s: &str| s.contains(['*', '?']);
            if pat.contains('/') {
                let pat = pat.strip_prefix('/').unwrap_or(pat);
                if let Some(name) = pat
                    .strip_prefix("**/")
                    .filter(|n| !n.is_empty() && !wild(n) && !n.contains('/'))
                {
                    set.deep.insert(name.to_string());
                } else if !wild(pat) {
                    set.anchored.push(Anchored::Literal(pat.to_string()));
                } else {
                    let cut = pat.find(['*', '?']).unwrap_or(pat.len());
                    set.anchored.push(Anchored::Glob {
                        pat: pat.to_string(),
                        head: pat[..cut].to_string(),
                    });
                }
                continue;
            }
            if !wild(pat) {
                set.literal.insert(pat.to_string());
            } else if let Some(rest) = pat.strip_prefix('*').filter(|r| !wild(r)) {
                set.components.push(Component::Suffix(rest.to_string()));
            } else if let Some(rest) = pat.strip_suffix('*').filter(|r| !wild(r)) {
                set.components.push(Component::Prefix(rest.to_string()));
            } else {
                set.components.push(Component::Glob(pat.to_string()));
            }
        }
        set
    }

    pub fn is_empty(&self) -> bool {
        self.literal.is_empty()
            && self.components.is_empty()
            && self.deep.is_empty()
            && self.anchored.is_empty()
    }

    pub fn matches(&self, rel_path: &str) -> bool {
        if !self.literal.is_empty() || !self.components.is_empty() || !self.deep.is_empty() {
            for (i, c) in rel_path.split('/').enumerate() {
                if self.literal.contains(c) || (i > 0 && self.deep.contains(c)) {
                    return true;
                }
                for p in &self.components {
                    let hit = match p {
                        Component::Suffix(s) => c.ends_with(s.as_str()),
                        Component::Prefix(s) => c.starts_with(s.as_str()),
                        Component::Glob(g) => glob_match(g, c),
                    };
                    if hit {
                        return true;
                    }
                }
            }
        }
        for a in &self.anchored {
            match a {
                Anchored::Literal(pat) => {
                    if rel_path
                        .strip_prefix(pat.as_str())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                    {
                        return true;
                    }
                }
                Anchored::Glob { pat, head } => {
                    if !rel_path.starts_with(head.as_str()) {
                        continue;
                    }
                    // The whole path is the last prefix the loop tries.
                    let mut end = 0usize;
                    for part in rel_path.split('/') {
                        end += part.len();
                        if glob_match(pat, &rel_path[..end]) {
                            return true;
                        }
                        end += 1;
                    }
                }
            }
        }
        false
    }
}
