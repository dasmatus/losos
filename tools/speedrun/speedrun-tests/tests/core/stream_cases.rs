//! Generated fast-export streams, and git path quoting.

use speedrun_core::prelude::*;
use std::fmt::Write as _;

use tear_pbt::prelude::*;

/// A path git would export: words, spaces and non-ASCII, no NUL.
pub(crate) fn export_path() -> Gen<String> {
    gens::vec(
        gens::constant_from([
            "dir".to_string(),
            "f.txt".to_string(),
            "sp ace".to_string(),
            "é.txt".to_string(),
            "q\"uote".to_string(),
            "tab\there".to_string(),
        ]),
        1..=3,
    )
    .map(|parts| parts.join("/"))
}

#[tear_pbt::test]
fn quoted_paths_unquote_to_themselves() {
    property(export_path(), |_cx, path| {
        prop_assert_eq!(path.quote_path().unquote_path(), path);
    })
    .example("sp ace/é.txt".to_string())
    .check();
}

#[derive(Clone, Debug)]
pub(crate) struct StreamCase {
    pub(crate) blobs: Vec<Vec<u8>>,
    pub(crate) paths: Vec<String>,
    pub(crate) gitlink: Option<Vec<u8>>,
    pub(crate) inline: Vec<u8>,
}

pub(crate) fn stream_case() -> Gen<StreamCase> {
    gens::tuple((
        gens::vec(gens::bytes_len(0..=24), 1..=3),
        gens::vec(export_path(), 1..=3),
        gens::option(gens::bytes_len(20)),
        gens::bytes_len(0..=12),
    ))
    .map(|(blobs, paths, gitlink, inline)| StreamCase {
        blobs,
        paths,
        gitlink,
        inline,
    })
}

/// The stream `git fast-export` would write for a case: its blobs,
/// one commit touching each path (and a gitlink and an inline blob),
/// and a merge commit deleting the first path.
pub(crate) fn render(case: &StreamCase) -> Vec<u8> {
    let mut s = Vec::new();
    for (n, blob) in case.blobs.iter().enumerate() {
        s.extend(format!("blob\nmark :{}\ndata {}\n", n + 1, blob.len()).bytes());
        s.extend_from_slice(blob);
        s.push(b'\n');
    }
    let c1 = case.blobs.len() + 1;
    s.extend(
        format!(
            "commit refs/heads/main\nmark :{c1}\nauthor A U Thor <a@x> 1700000000 +0000\ncommitter A U Thor <a@x> 1700000000 +0000\ndata 4\nmsg\n"
        )
        .bytes(),
    );
    for (n, path) in case.paths.iter().enumerate() {
        let mark = n % case.blobs.len() + 1;
        s.extend(format!("M 100644 :{mark} {}\n", path.quote_path()).bytes());
    }
    if let Some(sha) = &case.gitlink {
        let hex = sha.iter().fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        });
        s.extend(format!("M 160000 {hex} sub\n").bytes());
    }
    s.extend(format!("M 100644 inline in.txt\ndata {}\n", case.inline.len()).bytes());
    s.extend_from_slice(&case.inline);
    s.extend(b"\n\n");
    s.extend(
        format!(
            "commit refs/heads/main\nmark :{}\nauthor A U Thor <a@x> 1700000100 +0000\ncommitter A U Thor <a@x> 1700000100 +0000\ndata 3\nm2\nfrom :{c1}\nmerge :{c1}\nD {}\n\n",
            c1 + 1,
            case.paths[0].quote_path()
        )
        .bytes(),
    );
    s
}
