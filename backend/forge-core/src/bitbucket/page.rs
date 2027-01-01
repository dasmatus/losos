//! The paths of Bitbucket's API that an import reads.

use crate::import::{Asked, Source};
use alloc::format;
use alloc::string::String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Every pull request, and who took part in it.
    Requests(usize),
    Comments(i64, usize),
}

impl Asked for Page {
    fn path(&self, source: &Source) -> String {
        let rest = match self {
            Page::Requests(page) => format!(
                "pullrequests?state=OPEN&state=MERGED&state=DECLINED&state=SUPERSEDED&sort=created_on&fields=%2Bvalues.participants&pagelen=50&page={page}"
            ),
            Page::Comments(number, page) => {
                format!("pullrequests/{number}/comments?sort=created_on&pagelen=100&page={page}")
            }
        };
        format!("/repositories/{}/{rest}", source.path())
    }
}
