//! One version of an app as a commit: the files it writes and its message.

use super::{Kept, Meta};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

/// The parts of an app its repository holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Version<'a> {
    name: &'a str,
    summary: Option<&'a str>,
    /// What the builder was asked for.
    prompt: Option<&'a str>,
    source: &'a str,
}

impl Version<'_> {
    /// The files one version of an app writes. Any other file in the
    /// repository (a README the owner rewrote, notes, tests) is left as the
    /// head has it; the first version also gets a README
    /// ([`Self::first_files`]).
    #[must_use]
    pub fn files(&self) -> Vec<(&'static str, String)> {
        vec![
            (Kept::Source.as_str(), self.source.to_string()),
            (Kept::Meta.as_str(), Meta::text_of(self)),
        ]
    }

    /// The files of the app's next commit, its `first` or a later one.
    #[must_use]
    pub fn commit_files(&self, first: bool) -> Vec<(&'static str, String)> {
        if first {
            self.first_files()
        } else {
            self.files()
        }
    }

    /// [`Self::files`] and the README, for an app's first commit.
    #[must_use]
    pub fn first_files(&self) -> Vec<(&'static str, String)> {
        let mut all = vec![(Kept::Readme.as_str(), self.readme())];
        all.extend(self.files());
        all
    }

    fn readme(&self) -> String {
        let mut text = format!("# {}\n\n", self.name);
        if let Some(summary) = self.summary {
            text.push_str(summary);
            text.push_str("\n\n");
        }
        text.push_str(
            "An app on a LosOS box, kept here by the box. `app.jsx` is the app: one React \
             component, with the LosOS components, `useCollection` and `useStored` in scope. \
             `losos-app.json` holds its name.\n\n\
             Push a change to `main` and the box checks it, compiles it and runs it within a \
             minute. If the checks turn it down, the app stays as it was and its page on the \
             box says why. The app's data is not in this repository; it stays on the box.\n",
        );
        text
    }

    /// The commit message of a save: a subject and a body.
    #[must_use]
    pub fn save_message(&self, first: bool, problems: &[String]) -> (String, String) {
        let verb = if first { "Make" } else { "Change" };
        let mut body = String::new();
        if let Some(prompt) = self.prompt.filter(|_| first) {
            body.push_str("Written by Build with AI, asked for:\n\n");
            for line in prompt.lines() {
                body.extend(["> ", line, "\n"]);
            }
        }
        if !problems.is_empty() {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str("Saved with what the checks found:\n\n");
            for problem in problems {
                body.extend(["- ", problem, "\n"]);
            }
        }
        (format!("{verb} {}", self.name), body.trim_end().to_string())
    }

    /// The message of a commit a sync makes: an app from before its
    /// repository's first commit, or files the box writes differently from
    /// how a clone pushed them.
    #[must_use]
    pub fn sync_message(&self, first: bool) -> (String, String) {
        if first {
            return self.save_message(true, &[]);
        }
        (
            format!("Keep {} as the box has it", self.name),
            String::new(),
        )
    }

    /// The message of the commit that puts an app back after a push the
    /// checks turned down, so the history says why.
    #[must_use]
    pub fn refused_message(&self, pushed: &str, why: &str) -> (String, String) {
        let short: String = pushed.chars().take(7).collect();
        (
            format!("Keep {} as it was", self.name),
            format!("The box did not take {short}: {why}"),
        )
    }
}
