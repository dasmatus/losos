//! The check of a build's answer, and its try in the owner's page.

use super::super::{
    copied_example, try_problems, wait_for_report, Fault, Made, Streamed, Trial, Work,
};
use super::Run;
use crate::builder::StepKind;

impl Run<'_> {
    /// Check the answer, and try an app that passed in the page.
    pub(super) fn check(&self, answer: &Streamed, made: &Made, round: usize) -> Vec<String> {
        self.begin(StepKind::Check);
        let mut findings = match made {
            _ if answer.looped => Vec::new(),
            Ok(work) => self.problems_of(work),
            Err(Fault::NoApp) => {
                vec!["The answer has no ```jsx code block with the app in it.".to_string()]
            }
            Err(_) => Vec::new(),
        };
        self.end(&findings, Vec::new(), false);
        if let (
            Ok(Work {
                code: Some(code), ..
            }),
            true,
        ) = (made, findings.is_empty() && !answer.looped)
        {
            findings.extend(self.try_in_page(code, round));
        }
        findings
    }

    /// What the checks found wrong with the work, the copied example included.
    fn problems_of(&self, work: &Work) -> Vec<String> {
        let mut found = work.problems.clone();
        let text: String = work
            .files
            .iter()
            .map(|f| f.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if let Some(example) = copied_example(self.req.kind, &text, &self.req.prompt) {
            let noun = self.req.kind.noun();
            found.push(format!(
                "This is the example from the instructions, the {noun} for \"{example}\", not the {noun} that was asked for. Write the {noun} for what was asked."
            ));
        }
        found
    }

    /// Hand the app to the page to try, and read what it found.
    fn try_in_page(&self, code: &str, round: usize) -> Vec<String> {
        self.begin(StepKind::Try);
        let trial = format!("t{round}");
        self.update(&mut |build| {
            build.code = Some(code.to_string());
            build.trial = Some(Trial {
                id: trial.clone(),
                code: code.to_string(),
            });
        });
        let stopped = || self.stopped();
        let report = wait_for_report(self.config, self.shared, self.id, &trial, &stopped);
        self.update(&mut |build| build.trial = None);
        if let Some(report) = report {
            let found = try_problems(&report);
            self.end(&found, report.shown, false);
            found
        } else {
            self.end(&[], Vec::new(), true);
            Vec::new()
        }
    }
}
