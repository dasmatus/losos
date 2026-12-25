//! The command line's help in the person's language.

use super::{help, Cli};
use crate::i18n::t;
use clap::CommandFactory;
use help::Help;

/// The command line's help in the person's language.
pub struct Words;

impl Words {
    pub(super) fn localize(mut cmd: clap::Command, path: &[&str]) -> clap::Command {
        if let Some((_, key)) = Help::about().iter().find(|(p, _)| *p == path) {
            cmd = cmd.about(t(key));
        }
        let ids: Vec<String> = cmd
            .get_arguments()
            .map(|a| a.get_id().to_string())
            .collect();
        for id in ids {
            if let Some(key) = Help::arg_help(path, &id) {
                let options = t("tui.help.options");
                cmd = cmd.mut_arg(id, |a| {
                    let a = a.help(t(key));
                    if a.is_positional() {
                        a.help_heading(t("tui.help.arguments"))
                    } else {
                        a.help_heading(options)
                    }
                });
            }
        }
        let names: Vec<String> = cmd
            .get_subcommands()
            .map(|s| s.get_name().to_string())
            .collect();
        for name in names {
            let mut sub_path = path.to_vec();
            sub_path.push(&name);
            let sub_path: Vec<&str> = sub_path.clone();
            cmd = cmd.mut_subcommand(&name, |s| Self::localize(s, &sub_path));
        }
        cmd.subcommand_help_heading(t("tui.help.commands"))
            .help_template(format!(
                "{{about-with-newline}}\n{}: {{usage}}\n\n{{all-args}}{{after-help}}",
                t("tui.help.usage")
            ))
    }

    /// The command with the catalogue's words on it.
    #[must_use]
    pub fn localized() -> clap::Command {
        // The second line of the root's usage lines up under the first, after
        // the heading in whichever language it is.
        Self::with_usage_heading(t("tui.help.usage").chars().count())
    }

    /// The command, with the root's second usage line indented for a heading
    /// `heading` characters wide. Help uses the catalogue's heading; clap's
    /// error messages always say "Usage:".
    pub(super) fn with_usage_heading(heading: usize) -> clap::Command {
        let indent = " ".repeat(heading + 2);
        Self::localize(<Cli as CommandFactory>::command(), &[])
            .override_usage(format!("losos [OPTIONS] [URL]\n{indent}losos <COMMAND>"))
            .about(t("tui.help.what"))
            .after_help(format!("{}\n{}", t("tui.help.keychain"), t("tui.help.ci")))
    }
}
