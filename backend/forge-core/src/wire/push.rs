//! What the start of a push's body says.

use super::{Packet, Packets};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One ref a push updates.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(new, name))]
pub struct RefUpdate {
    old: String,
    new: String,
    name: String,
}

/// The refs a push updates and its push options.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Push {
    updates: Vec<RefUpdate>,
    options: Vec<String>,
}

impl Push {
    /// Read the start of a push. `None` while the bytes run out before the
    /// options end, or when they are not a push.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Push> {
        let mut packets = Packets::of(bytes);
        let mut updates = Vec::new();
        let mut options_follow = false;
        while let Packet::Line(line) = packets.read()? {
            let (line, caps) = match line.iter().position(|b| *b == 0) {
                Some(nul) => (&line[..nul], Some(&line[nul + 1..])),
                None => (line, None),
            };
            if let Some(caps) = caps {
                options_follow = String::from_utf8_lossy(caps)
                    .split_whitespace()
                    .any(|cap| cap == "push-options");
            }
            let line = String::from_utf8_lossy(line);
            let line = line.trim_end_matches('\n');
            if line.starts_with("shallow ") {
                continue;
            }
            let mut parts = line.splitn(3, ' ');
            let (Some(old), Some(new), Some(name)) = (parts.next(), parts.next(), parts.next())
            else {
                return None;
            };
            updates.push(RefUpdate {
                old: old.to_string(),
                new: new.to_string(),
                name: name.to_string(),
            });
        }
        let mut options = Vec::new();
        if options_follow {
            while let Packet::Line(line) = packets.read()? {
                options.push(
                    String::from_utf8_lossy(line)
                        .trim_end_matches('\n')
                        .to_string(),
                );
            }
        }
        Some(Push { updates, options })
    }

    /// The refs a push's command list names, or `None` when the request
    /// does not start with one. Stricter than [`Push::parse`], as what a
    /// person may push to is decided on it.
    #[must_use]
    pub fn refs(body: &[u8]) -> Option<Vec<String>> {
        let mut packets = Packets::of(body);
        let mut refs = Vec::new();
        while let Packet::Line(line) = packets.read()? {
            let line = line.split(|b| *b == 0).next()?;
            let line = core::str::from_utf8(line).ok()?.trim_end_matches('\n');
            // `<old> <new> <ref>`; a push certificate or shallow line is not
            // a command, and is refused rather than read around.
            let mut parts = line.splitn(3, ' ');
            let (Some(old), Some(new), Some(name)) = (parts.next(), parts.next(), parts.next())
            else {
                return None;
            };
            if old.len() < 40 || new.len() < 40 {
                return None;
            }
            refs.push(name.to_string());
        }
        Some(refs)
    }

    /// The capabilities a push asks for, after the NUL of its first command.
    #[must_use]
    pub fn capabilities(body: &[u8]) -> Vec<String> {
        let Some(line) = Packets::of(body).line() else {
            return Vec::new();
        };
        let Some(nul) = line.iter().position(|b| *b == 0) else {
            return Vec::new();
        };
        String::from_utf8_lossy(&line[nul + 1..])
            .split_whitespace()
            .map(str::to_string)
            .collect()
    }
}

#[cfg(test)]
mod tests;
