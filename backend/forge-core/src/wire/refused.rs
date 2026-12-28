//! The answer to a push refused before git saw it.

use super::PktLine;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A push git never gets to see.
pub struct RefusedPush;

impl RefusedPush {
    /// The most of the report one side-band packet holds, for the band the
    /// client asked for, if any.
    fn band(caps: &[String]) -> Option<usize> {
        if caps.iter().any(|cap| cap == "side-band-64k") {
            Some(65515)
        } else if caps.iter().any(|cap| cap == "side-band") {
            Some(995)
        } else {
            None
        }
    }

    /// The refusal as git reads one: every ref `ng` with the reason, so
    /// `git push` prints it beside each ref instead of a bare HTTP status.
    /// Inside the side band when the client asked for it, with the reason
    /// once more as a `remote:` line.
    #[must_use]
    pub fn report(refs: &[String], caps: &[String], reason: &str) -> Vec<u8> {
        let reason = reason.replace(['\n', '\r'], " ");
        let mut report = PktLine::of("unpack ok\n");
        for name in refs {
            report.extend(PktLine::of(&format!("ng {name} {reason}\n")));
        }
        report.extend_from_slice(PktLine::flush());
        let Some(band) = Self::band(caps) else {
            return report;
        };
        let mut out = Vec::new();
        let mut packet = |channel: u8, data: &[u8]| {
            out.extend(format!("{:04x}", data.len() + 5).into_bytes());
            out.push(channel);
            out.extend_from_slice(data);
        };
        packet(2, format!("{reason}\n").as_bytes());
        for chunk in report.chunks(band) {
            packet(1, chunk);
        }
        out.extend_from_slice(PktLine::flush());
        out
    }
}

#[cfg(test)]
mod tests;
