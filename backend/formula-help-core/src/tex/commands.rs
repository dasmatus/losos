//! The commands and environments worth suggesting, all of which
//! `math-core` draws: the tests hold that.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_editor_core::{Offer, Sort};
use serde_json::Value;

/// One command: how it is written, with what is filled in as `<name>`.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Command {
    /// With its backslash: `\frac`.
    name: String,
    written: String,
    sort: Sort,
    /// What it draws, for a symbol.
    draws: String,
    about: Option<String>,
}

impl Command {
    /// One of the file's: its name is what stands before a brace, a
    /// bracket or a space.
    fn structure(written: &str) -> Command {
        let end = written.find(|letter: char| !letter.is_ascii_alphabetic());
        let name = &written[..end.unwrap_or(written.len())];
        // The second way to write a command goes by all of it.
        let rooted = written.starts_with("sqrt[");
        Command {
            name: format!("\\{}", if rooted { "sqrt[n]" } else { name }),
            written: format!("\\{written}"),
            sort: Sort::Function,
            draws: String::new(),
            about: Some(format!(
                "formulaHelp.tex.{}",
                if rooted { "root" } else { name }
            )),
        }
    }

    fn word(name: &str) -> Command {
        let name = format!("\\{name}");
        Command {
            written: format!("{name} "),
            name,
            sort: Sort::Method,
            draws: String::new(),
            about: Some("formulaHelp.tex.function".to_string()),
        }
    }

    fn symbol(name: &str, draws: &str) -> Command {
        let name = format!("\\{name}");
        Command {
            written: name.clone(),
            name,
            sort: Sort::Value,
            draws: draws.to_string(),
            about: None,
        }
    }

    /// As documentation writes it, with what a symbol draws after it.
    pub(crate) fn shape(&self) -> String {
        let shape = self.written.replace(['<', '>'], "");
        format!("{} {}", shape.trim_end(), self.draws)
            .trim_end()
            .to_string()
    }

    /// A place to fill in for each `<name>`.
    fn holes(written: &str) -> String {
        let mut pieces = written.split('<');
        let mut snippet: String = pieces.next().unwrap_or_default().to_string();
        for (hole, piece) in pieces.enumerate() {
            let after = piece.split_once('>').map_or("", |(_, after)| after);
            snippet = format!("{snippet}${{{}}}{after}", hole + 1);
        }
        snippet
    }

    pub(crate) fn offer(&self) -> Offer {
        Offer::build()
            .name(self.name.clone())
            .sort(self.sort)
            .shape(self.shape())
            .snippet(Command::holes(&self.written))
            .about(self.about.clone())
            .done()
    }
}

/// `commands.json` and `symbols.txt`.
#[derive(Debug, Clone)]
pub(crate) struct Commands {
    read: Value,
}

impl Commands {
    pub(crate) fn read() -> Commands {
        let read = serde_json::from_str(include_str!("commands.json"));
        Commands {
            read: read.unwrap_or_default(),
        }
    }

    /// The structures, then symbols, then the names of functions.
    pub(crate) fn all(&self) -> Vec<Command> {
        let structures = self.read["commands"].as_array().into_iter().flatten();
        let structures = structures.filter_map(|written| written.as_str().map(Command::structure));
        let words: Vec<&str> = include_str!("symbols.txt").split_whitespace().collect();
        let (symbols, _) = words.as_chunks::<2>();
        let symbols = symbols
            .iter()
            .map(|[name, draws]| Command::symbol(name, draws));
        let functions = self.read["functions"].as_str().unwrap_or_default();
        let functions = functions.split(' ').map(Command::word);
        structures.chain(symbols).chain(functions).collect()
    }

    pub(crate) fn offers(&self) -> Vec<Offer> {
        self.all().iter().map(Command::offer).collect()
    }

    /// The command of a name, or the environment.
    pub(crate) fn named(&self, name: &str) -> Option<Command> {
        if name.starts_with('\\') {
            return self.all().into_iter().find(|command| command.name == name);
        }
        let body = self.bodies().find(|(one, _)| *one == name)?.1;
        Some(Command {
            name: name.to_string(),
            written: format!("\\begin{{{name}}} {body} \\end{{{name}}}"),
            sort: Sort::Class,
            draws: String::new(),
            about: Some(format!("formulaHelp.tex.{name}")),
        })
    }

    fn bodies(&self) -> impl Iterator<Item = (&str, &str)> {
        let bodies = self.read["environments"].as_object().into_iter().flatten();
        bodies.filter_map(|(name, body)| Some((name.as_str(), body.as_str()?)))
    }

    /// Environments after `\begin{`, each with its body and its end. A `}`
    /// already behind the place closes the end instead.
    pub(crate) fn environments(&self, closed: bool) -> Vec<Offer> {
        let named = self.bodies().filter_map(|(name, body)| {
            let last = if closed { "" } else { "}" };
            let written = format!("{name}}} {body} \\end{{{name}{last}");
            let command = self.named(name)?;
            let offer = Offer::build().name(name.to_string()).sort(Sort::Class);
            let offer = offer
                .shape(name.to_string())
                .snippet(Command::holes(&written));
            Some(offer.about(command.about).done())
        });
        named.collect()
    }

    /// The one environment that can end here.
    pub(crate) fn end(open: &str, closed: bool) -> Vec<Offer> {
        let last = if closed { "" } else { "}" };
        let offer = Offer::build().name(open.to_string()).sort(Sort::Class);
        let offer = offer
            .shape(open.to_string())
            .snippet(format!("{open}{last}"));
        vec![offer.about(Some(format!("formulaHelp.tex.{open}"))).done()]
    }

    /// The keys of every description.
    pub(crate) fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .all()
            .iter()
            .filter_map(|one| one.about.clone())
            .collect();
        keys.extend(
            self.bodies()
                .map(|(name, _)| format!("formulaHelp.tex.{name}")),
        );
        keys
    }
}
