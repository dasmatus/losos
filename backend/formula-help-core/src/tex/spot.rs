//! What is being written at a place in a `TeX` formula.

use alloc::vec::Vec;
use core::ops::Range;

/// Where the word being written starts, and what it can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot<'a> {
    Command {
        from: usize,
    },
    /// The name after `\begin{`, and whether a `}` follows it.
    Begins {
        from: usize,
        closed: bool,
    },
    /// The name after `\end{`, with the environment still open.
    Ends {
        from: usize,
        open: Option<&'a str>,
        closed: bool,
    },
}

impl<'a> Spot<'a> {
    /// A command from its backslash on, or an environment's name.
    pub(super) fn word(text: &str, at: usize) -> Option<Range<usize>> {
        let holds = |word: &Range<usize>| word.start <= at && at <= word.end;
        let commands = Spot::commands(text);
        let mut names = commands
            .iter()
            .filter_map(|command| Spot::name(text, command));
        let name = names.find_map(|(_, name)| holds(&name).then_some(name));
        name.or_else(|| commands.iter().find(|word| holds(word)).cloned())
    }

    pub(super) fn at(text: &'a str, at: usize) -> Spot<'a> {
        let commands = Spot::commands(text);
        let closed = text.get(at..).is_some_and(|rest| rest.starts_with('}'));
        for command in &commands {
            // At its last letter a command is still being written.
            if command.start < at && at <= command.end {
                return Spot::Command {
                    from: command.start,
                };
            }
            let Some((begins, name)) = Spot::name(text, command) else {
                continue;
            };
            if name.start <= at && at <= name.end {
                let from = name.start;
                return if begins {
                    Spot::Begins { from, closed }
                } else {
                    let open = Spot::open(text, &commands, command.start);
                    Spot::Ends { from, open, closed }
                };
            }
        }
        Spot::Command { from: at }
    }

    /// The innermost environment open before a byte.
    fn open(text: &'a str, commands: &[Range<usize>], before: usize) -> Option<&'a str> {
        let mut open: Vec<&str> = Vec::new();
        for command in commands.iter().filter(|command| command.start < before) {
            match Spot::name(text, command) {
                Some((true, name)) => open.push(&text[name]),
                Some((false, _)) => {
                    open.pop();
                }
                None => {}
            }
        }
        open.pop()
    }

    /// The name of the environment a `\begin` or an `\end` is of, and
    /// whether it begins it.
    fn name(text: &str, command: &Range<usize>) -> Option<(bool, Range<usize>)> {
        let begins = match &text[command.clone()] {
            "\\begin" => true,
            "\\end" => false,
            _ => return None,
        };
        let from = command.end + 1;
        let rest = text[command.end..].strip_prefix('{')?;
        let length = rest.find(|letter: char| !letter.is_ascii_alphabetic() && letter != '*');
        Some((begins, from..from + length.unwrap_or(rest.len())))
    }

    /// Every command: a backslash with the letters after it, or with one
    /// other sign.
    pub(super) fn commands(text: &str) -> Vec<Range<usize>> {
        let mut commands = Vec::new();
        let mut at = 0;
        while let Some(found) = text.get(at..).and_then(|rest| rest.find('\\')) {
            let from = at + found;
            let rest = &text[from + 1..];
            let letters = rest.find(|letter: char| !letter.is_ascii_alphabetic());
            let length = match letters.unwrap_or(rest.len()) {
                0 => rest.chars().next().map_or(0, char::len_utf8),
                letters => letters,
            };
            at = from + 1 + length;
            commands.push(from..at);
        }
        commands
    }
}
