//! What is wrong with an app, as sentences the owner reads and the model
//! can act on in its next turn.

use core::fmt;

use super::Names;

/// One problem. Lines count from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem<'a> {
    Empty,
    /// The source does not parse, and nothing says where.
    NotJsx,
    Syntax {
        line: usize,
        message: &'a str,
        text: &'a str,
    },
    /// An import of a package the frame does not have.
    Package {
        line: usize,
        package: &'a str,
    },
    NoEntry,
    /// A `const`, `let` or class read before the line that makes it.
    UsedEarly {
        used: usize,
        made: usize,
        name: &'a str,
    },
    /// A collection used like a list (`notes.map`).
    NotAList {
        line: usize,
        name: &'a str,
        member: &'a str,
    },
    /// A name nothing makes; its line when the source holds it as a word.
    Unknown {
        line: Option<usize>,
        name: &'a str,
    },
    LososMember {
        line: usize,
        member: &'a str,
    },
    /// The compiler's own complaint.
    Compile {
        line: usize,
        message: &'a str,
    },
}

impl fmt::Display for Problem<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Empty => {
                f.write_str("The app is empty. Write it as function App() { ... }.")
            }
            Problem::NotJsx => f.write_str("The code does not parse as JSX."),
            Problem::Syntax { line, message, text } => write!(
                f,
                "Line {line} has a syntax error ({}): {text}",
                message.trim_end_matches('.')
            ),
            Problem::Package { line, package } => write!(
                f,
                "Line {line}: the app imports \"{package}\", but apps cannot use packages. Use only React's hooks and the LosOS components, without any import."
            ),
            Problem::NoEntry => f.write_str(
                "There is no App component. Write the app as function App() { ... } that returns a <Page>.",
            ),
            Problem::UsedEarly { used, made, name } => write!(
                f,
                "Line {used}: {name} is used before line {made}, which makes it, so the app stops as it starts. Move line {made} above line {used}."
            ),
            Problem::NotAList { line, name, member } => write!(
                f,
                "Line {line}: {name} is a collection, not a list: its entries are {name}.items. Write {name}.items.{member} instead of {name}.{member}."
            ),
            Problem::Unknown { line, name } => Problem::unknown(f, *line, name),
            Problem::LososMember { line, member } => write!(
                f,
                "Line {line}: losos.{member} does not exist. losos has only metric, lang and user."
            ),
            Problem::Compile { line, message } => {
                write!(f, "Line {line}: {}", message.trim_end_matches('.'))
            }
        }
    }
}

impl Problem<'_> {
    fn unknown(f: &mut fmt::Formatter<'_>, line: Option<usize>, name: &str) -> fmt::Result {
        if let Some(line) = line {
            write!(f, "Line {line}: ")?;
        }
        if let Some(instead) = Names::instead_of(name) {
            write!(f, "{name} does not work in an app on the box; {instead}.")
        } else if Names::is_component(name) {
            write!(
                f,
                "there is no component called {name}. The components are {}. Use one of them or plain HTML elements, or write function {name}() yourself.",
                Names::Components.all().join(", ")
            )
        } else if name.starts_with("use") {
            write!(
                f,
                "there is no hook called {name}. Use {} or {}.",
                Names::Hooks.all()[..5].join(", "),
                Names::Data.all()[..2].join(" or ")
            )
        } else {
            write!(
                f,
                "{name} is used but never defined. Define it, or use a name that exists."
            )
        }
    }
}
