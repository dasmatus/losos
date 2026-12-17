//! Properties of speedrun-core: chunking, objects, trees, merge, sync
//! planning, check detection, globs and the git fast-export parser.
//! Each one states a rule for every generated input; the fixed cases
//! the earlier example tests used are pinned with `.example(…)`.

#![forbid(unsafe_code)]
mod check;
mod chunks;
mod fixtures;
mod globs;
mod inline_vec;
mod markers;
mod merges;
mod stream;
mod stream_cases;
mod sync;
mod trees;
