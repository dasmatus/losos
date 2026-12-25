//! The panel while a problem report is sent.

use super::text::Text;
use super::Row;
use alloc::vec;
use alloc::vec::Vec;

/// Sending a report, from asking for a code to how it ended.
pub struct Sending;

impl Sending {
    /// Asking GitHub for a code.
    #[must_use]
    pub fn starting() -> Vec<Row> {
        vec![
            Row::Head("Sending the report".into()),
            Row::Gap,
            Row::Current("Asking GitHub for a code".into()),
            Row::Gap,
            Row::Muted("Press any key to stop.".into()),
        ]
    }

    /// The code the person enters on GitHub.
    #[must_use]
    pub fn code(uri: &str, code: &str) -> Vec<Row> {
        vec![
            Row::Head("Sending the report".into()),
            Row::Gap,
            Row::Plain("On a phone or another computer, open".into()),
            Row::Strong(uri.trim_start_matches("https://").into()),
            Row::Plain("sign in to GitHub and enter this code:".into()),
            Row::Gap,
            Row::Strong(code.into()),
            Row::Gap,
            Row::Current("Waiting for the code".into()),
            Row::Muted("The report is sent as the account that enters it.".into()),
            Row::Muted("Press any key to stop.".into()),
        ]
    }

    /// The report went out: where it is now.
    #[must_use]
    pub fn done(url: &str, existing: bool) -> Vec<Row> {
        let headline = if existing {
            "Added to a report already open"
        } else {
            "Report sent"
        };
        vec![
            Row::Head(headline.into()),
            Row::Gap,
            Row::Strong(url.trim_start_matches("https://").into()),
            Row::Muted("Thank you. Press any key to go on.".into()),
        ]
    }

    /// The report did not go out, and why.
    #[must_use]
    pub fn failed(why: &str) -> Vec<Row> {
        let mut rows = vec![Row::Warn("The report was not sent".into()), Row::Gap];
        rows.extend(Text::rows(&Text::sentence(why), Row::Plain));
        rows.extend([
            Row::Gap,
            Row::Strong("Press R to try again, any other key to go on.".into()),
        ]);
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, Sending};

    #[test]
    fn the_code_screen_names_the_page_without_its_scheme() {
        assert!(
            Sending::code("https://github.com/login/device", "ABCD-1234")
                .contains(&Row::Strong("github.com/login/device".into()))
        );
    }

    #[test]
    fn a_report_not_sent_can_be_tried_again() {
        let rows = Sending::failed("the code ran out");
        assert!(rows.contains(&Row::Plain("The code ran out.".into())));
        assert!(rows.contains(&Row::Strong(
            "Press R to try again, any other key to go on.".into()
        )));
    }
}
