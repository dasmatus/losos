//! The fast-export parser, whole and streaming.

use crate::stream_cases::*;
use speedrun_core::prelude::*;

use speedrun_core::gitstream::{ExportItem, GitChange, StreamParser};
use tear_pbt::prelude::*;

#[tear_pbt::test]
fn fast_export_streams_parse_to_what_was_written() {
    property(stream_case(), |_cx, case| {
        let items = (render(&case)).parse_git_stream().unwrap();
        prop_assert_eq!(items.len(), case.blobs().len() + 2);
        for (n, blob) in case.blobs().iter().enumerate() {
            match &items[n] {
                ExportItem::Blob { mark, data } => {
                    prop_assert_eq!(*mark, n as u64 + 1);
                    prop_assert_eq!(data, blob);
                }
                other => panic!("blob expected: {other:?}"),
            }
        }
        match &items[case.blobs().len()] {
            ExportItem::Commit {
                changes, author, ..
            } => {
                prop_assert_eq!(author.as_ref().unwrap().time(), 1_700_000_000);
                let mut want: Vec<GitChange> = case
                    .paths()
                    .iter()
                    .enumerate()
                    .map(|(n, p)| GitChange::Modify {
                        mode: Mode::File,
                        blob_mark: (n % case.blobs().len() + 1) as u64,
                        path: p.clone(),
                    })
                    .collect();
                if let Some(sha) = case.gitlink() {
                    want.push(GitChange::Gitlink {
                        sha: sha.clone().try_into().unwrap(),
                        path: "sub".into(),
                    });
                }
                want.push(GitChange::Inline {
                    mode: Mode::File,
                    path: "in.txt".into(),
                    data: case.inline().clone(),
                });
                prop_assert_eq!(changes, &want);
            }
            other => panic!("commit expected: {other:?}"),
        }
        match &items[case.blobs().len() + 1] {
            ExportItem::Commit {
                from,
                merges,
                changes,
                ..
            } => {
                let c1 = case.blobs().len() as u64 + 1;
                prop_assert_eq!(*from, Some(c1));
                prop_assert_eq!(merges, &[c1]);
                prop_assert_eq!(changes.len(), 1);
            }
            other => panic!("merge commit expected: {other:?}"),
        }
    })
    .check();
}

#[tear_pbt::test]
fn the_streaming_parser_agrees_with_the_whole_slice_parse() {
    property(
        (stream_case(), gens::usize_range(1..=64), gens::bool()),
        |cx, (case, piece, on_lines)| {
            let stream = render(&case);
            let expect = stream.parse_git_stream().unwrap();
            let pieces: Vec<&[u8]> = if on_lines {
                // Every push ends exactly where the parser wants the
                // next line.
                cx.collect("line-aligned");
                stream.split_inclusive(|b| *b == b'\n').collect()
            } else {
                stream.chunks(piece).collect()
            };
            let mut parser = StreamParser::new();
            let mut got = Vec::new();
            for p in pieces {
                parser.push_data(p);
                while let Some(item) = parser.next_item().unwrap() {
                    got.push(item);
                }
            }
            parser.finish();
            while let Some(item) = parser.next_item().unwrap() {
                got.push(item);
            }
            prop_assert_eq!(got, expect);
        },
    )
    .check();
}

#[tear_pbt::test]
fn a_stream_cut_short_is_an_error_not_a_wait() {
    property(
        (gens::usize_range(1..=64), gens::usize_range(1..=64)),
        |_cx, (declared, have)| {
            assume!(have < declared);
            let mut parser = StreamParser::new();
            let mut s = format!("blob\nmark :1\ndata {declared}\n").into_bytes();
            s.extend(std::iter::repeat_n(b'x', have));
            parser.push_data(&s);
            parser.finish();
            prop_assert!(parser.next_item().is_err());
        },
    )
    .check();
}
