//! The command line, with clap's derive. The words of `--help` come from the
//! catalogue, so the help reads in the language the rest does: clap builds
//! the command from the types below, and [`localized`] puts the catalogue's
//! sentences on it before it parses anything.

use clap::{ArgAction, Args, FromArgMatches, Parser, Subcommand};
pub use words::Words;

use crate::VERSION;

mod auth;
mod computer;
mod credentials;
mod edge;
mod graph;
mod help;
mod sync;
mod words;

pub use auth::AuthCommand;
pub use computer::{CloudCommand, ReposCommand};
pub use credentials::CredentialsCommand;
pub use edge::{EdgeCommand, EscrowCommand, SecretCommand};
pub use graph::GraphArgs;
pub use sync::{Switch, SyncArgs, SyncCommand};

#[derive(Debug, Parser, losos_fields::Fields)]
#[fields(get, take(command))]
#[command(
    name = "losos",
    version = VERSION,
    disable_help_flag = true,
    disable_version_flag = true,
    disable_help_subcommand = true,
    max_term_width = 100
)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    /// The host to open, as `losos open` takes it.
    #[arg(value_name = "URL")]
    url: Option<String>,

    #[command(flatten)]
    global: Global,
}

#[derive(Debug, Clone, Args, losos_fields::Fields)]
#[fields(get(host, theme, events, verbose), edit(host))]
pub struct Global {
    #[arg(long, global = true, value_name = "URL")]
    host: Option<String>,

    #[arg(long, global = true, value_name = "en|sk|de")]
    lang: Option<String>,

    #[arg(long, global = true, value_name = "dark|light", value_parser = ["dark", "light"], hide_possible_values = true)]
    theme: Option<String>,

    #[arg(long = "json", global = true)]
    events: bool,

    #[arg(short, long, global = true, action = ArgAction::Count)]
    verbose: u8,

    #[arg(short = 'h', long, global = true, action = ArgAction::Help)]
    help: Option<bool>,

    #[arg(short = 'V', long, action = ArgAction::Version)]
    version: Option<bool>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Open {
        #[arg(value_name = "URL")]
        url: Option<String>,
    },
    Login {
        #[arg(value_name = "URL")]
        url: String,
        #[arg(long, value_name = "FINGERPRINT")]
        key: Option<String>,
        #[arg(long, value_name = "FPR")]
        fingerprint: Option<String>,
    },
    Logout {
        #[arg(value_name = "URL")]
        url: String,
    },
    Auth {
        #[command(subcommand)]
        command: AuthCommand,
    },
    Hosts,
    Key {
        #[command(subcommand)]
        command: KeyCommand,
    },
    Call {
        #[arg(value_name = "METHOD")]
        method: String,
        #[arg(value_name = "PATH")]
        path: String,
        #[arg(value_name = "JSON")]
        json: Option<String>,
    },
    Graph(GraphArgs),
    Edge {
        #[command(subcommand)]
        command: EdgeCommand,
    },
    Ci {
        #[command(subcommand)]
        command: CiCommand,
    },
    Cloud {
        #[command(subcommand)]
        command: CloudCommand,
    },
    #[command(alias = "git")]
    Repos {
        #[command(subcommand)]
        command: ReposCommand,
    },
    Sync(SyncArgs),
    Agents {
        #[command(subcommand)]
        command: Option<AgentsCommand>,
    },
    Mcp,
    Credentials {
        #[command(subcommand)]
        command: CredentialsCommand,
    },
    Options {
        #[command(subcommand)]
        command: Option<OptionsCommand>,
    },
    Bfs {
        #[arg(long, value_name = "true|false", default_value = "true", value_parser = crate::bfs::parse_edge, action = ArgAction::Set)]
        edge: bool,
        #[arg(long, value_name = "REF")]
        flake: Option<String>,
        #[arg(long = "out-link", value_name = "PATH", requires = "no_container")]
        out_link: Option<String>,
        #[arg(long = "out-dir", value_name = "DIR", conflicts_with = "no_container")]
        out_dir: Option<String>,
        #[arg(long = "no-container")]
        no_container: bool,
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    SelfUpdate {
        #[arg(long)]
        check: bool,
        #[arg(long, value_name = "TAG")]
        tag: Option<String>,
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum AgentsCommand {
    List,
    Install {
        #[arg(value_name = "TOOL")]
        tools: Vec<String>,
        #[arg(short, long)]
        yes: bool,
    },
    Remove {
        #[arg(value_name = "TOOL")]
        tools: Vec<String>,
        #[arg(short, long)]
        yes: bool,
    },
    /// One line for the installer: the AI tools found, when the companion
    /// is in none of them yet.
    #[command(hide = true)]
    Hint,
    /// One question as the companion asks it, to see what it can reach.
    #[command(hide = true)]
    Call(GraphArgs),
}

#[derive(Debug, Subcommand)]
pub enum OptionsCommand {
    List {
        #[arg(value_name = "FILTER")]
        filter: Option<String>,
    },
    Get {
        #[arg(value_name = "NAME")]
        name: String,
    },
    Set {
        #[arg(value_name = "NAME")]
        name: String,
        #[arg(value_name = "VALUE")]
        value: String,
        #[arg(long)]
        yes: bool,
    },
    Unset {
        #[arg(value_name = "NAME")]
        name: String,
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    Import {
        #[arg(value_name = "FILE", required_unless_present = "gpg")]
        file: Option<String>,
        #[arg(long, value_name = "ID", conflicts_with = "file")]
        gpg: Option<String>,
    },
    List,
    Remove {
        #[arg(value_name = "FINGERPRINT")]
        fingerprint: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum CiCommand {
    Setup {
        #[arg(long, value_name = "URL")]
        edge: String,
        #[arg(long, value_name = "OWNER/NAME", default_value = "dasmatus/losos")]
        repo: String,
        #[arg(long)]
        print: bool,
    },
}

/// Parse `args` (the program's name first) with the localized command.
/// # Errors
/// When `args` do not parse, or ask for help or the version.
pub fn parse(args: &[String]) -> Result<Cli, clap::Error> {
    use clap::error::ErrorKind;
    let for_errors = || Words::with_usage_heading("Usage".len());
    let matches = match Words::localized().try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            return Err(e)
        }
        Err(e) => {
            // Again, so the usage under the error lines up under "Usage:".
            return Err(for_errors().try_get_matches_from(args).err().unwrap_or(e));
        }
    };
    let cli = Cli::from_arg_matches(&matches)?;
    // `losos <url>` is short for `losos open <url>`; with a command after it
    // the URL would be dropped without a word. Global options may come
    // first, so clap's own conflict rule cannot say this.
    if let (Some(url), Some(_)) = (&cli.url, &cli.command) {
        return Err(for_errors().error(
            ErrorKind::ArgumentConflict,
            crate::tr!("tui.help.urlBeforeCommand", url = url),
        ));
    }
    Ok(cli)
}

/// `--lang` before clap runs, so clap's own help is in that language too.
#[must_use]
pub fn lang_flag(args: &[String]) -> Option<String> {
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--" {
            break;
        }
        if let Some(v) = arg.strip_prefix("--lang=") {
            return Some(v.to_string());
        }
        if arg == "--lang" {
            return iter.next().cloned();
        }
    }
    None
}

#[cfg(test)]
mod tests;
