//! The report as the person reads it before it is sent.

use alloc::format;
use alloc::string::String;

/// A report's title and text, laid out for a person.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Page<'text> {
    title: &'text str,
    body: &'text str,
}

impl Page<'_> {
    /// The console the report is read on: 7, which no login takes (tty3 to
    /// tty6 log root in, and a getty starting there would wipe it), unless
    /// `setting` is another number.
    #[must_use]
    pub fn console(setting: Option<&str>) -> u32 {
        setting.and_then(|text| text.parse().ok()).unwrap_or(7)
    }

    /// The report's file.
    #[must_use]
    pub fn file(&self) -> String {
        format!("# {}\n\n{}", self.title, self.body)
    }

    /// The text in the pager: what this is, how to send it, and the file.
    #[must_use]
    pub fn view(&self) -> String {
        format!(
            "This is the whole report the installer would send to GitHub, in public.\n\
             Nothing has been sent. Arrows and Page Up/Down scroll; hold Alt and press\n\
             F1 to go back, then R to send it.\n\n{}",
            self.file()
        )
    }
}

#[cfg(test)]
mod tests;
