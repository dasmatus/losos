//! Reading a stranger's Compose file for anything that would get around the
//! box's protections, before any of it is used. A key that is not known is
//! refused, so nothing new in Compose slips through. The made file goes
//! through the box's own check after this one.

use alloc::string::String;

use serde_json::Value;

use super::Unfit;
use crate::guard::Guard;

/// What is done about a key of a service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyRule {
    /// It is read, or means nothing here and is left out.
    Fine,
    /// It asks for more than a container here has.
    Rights,
    /// It needs something beside the file.
    File,
}

impl KeyRule {
    fn of(key: &str) -> Self {
        match key {
            "image" | "command" | "entrypoint" | "working_dir" | "user" | "environment"
            | "volumes" | "ports" | "expose" | "depends_on" | "healthcheck" | "init" | "tmpfs"
            | "shm_size" | "stop_signal" | "stop_grace_period" | "restart" | "container_name"
            | "hostname" | "domainname" | "networks" | "deploy" | "logging" | "labels"
            | "mem_limit" | "memswap_limit" | "mem_reservation" | "mem_swappiness" | "cpus"
            | "cpu_shares" | "cpu_quota" | "cpuset" | "ulimits" | "scale" | "profiles" | "dns"
            | "dns_search" | "dns_opt" | "mac_address" | "links" | "tty" | "stdin_open"
            | "platform" | "pull_policy" | "read_only" | "cap_drop" | "annotations" | "attach"
            | "pids_limit" | "env_file" => Self::Fine,
            "build" | "extends" | "secrets" | "configs" => Self::File,
            extension if extension.starts_with("x-") => Self::Fine,
            _ => Self::Rights,
        }
    }
}

/// The static check of one service.
pub(crate) struct Analysis<'a> {
    service: &'a Value,
    guard: &'a Guard,
}

impl<'a> Analysis<'a> {
    pub(crate) fn of(service: &'a Value, guard: &'a Guard) -> Self {
        Self { service, guard }
    }

    /// # Errors
    /// The first thing in it that rules the file out.
    pub(crate) fn check(&self) -> Result<(), Unfit> {
        let fields = self.service.as_object().ok_or(Unfit::Shape)?;
        let has_image = fields.contains_key("image");
        for (key, value) in fields {
            if Self::is_nothing(value) || (key == "build" && has_image) {
                continue;
            }
            match KeyRule::of(key) {
                KeyRule::Fine => {}
                KeyRule::File => return Err(Unfit::File),
                KeyRule::Rights if Self::is_harmless(key, value) => {}
                KeyRule::Rights => return Err(Unfit::Rights),
            }
        }
        for key in ["command", "entrypoint", "healthcheck", "user", "tmpfs"] {
            fields.get(key).map_or(Ok(()), |value| self.words(value))?;
        }
        Ok(())
    }

    /// A switch that is off, or a list with nothing in it.
    fn is_nothing(value: &Value) -> bool {
        match value {
            Value::Null | Value::Bool(false) => true,
            Value::Array(items) => items.is_empty(),
            Value::Object(fields) => fields.is_empty(),
            _ => false,
        }
    }

    /// The network every service here has anyway, and the one option that
    /// takes rights away. `unconfined` and `container:` are not among them.
    fn is_harmless(key: &str, value: &Value) -> bool {
        match key {
            "network_mode" => matches!(value.as_str(), Some("host" | "bridge" | "default")),
            "security_opt" => value.as_array().is_some_and(|options| {
                options.iter().all(|option| {
                    option
                        .as_str()
                        .is_some_and(|text| text.starts_with("no-new-privileges"))
                })
            }),
            _ => false,
        }
    }

    /// What a program is started with: nothing that reaches for the host or
    /// another address, and nothing that turns signing in off.
    fn words(&self, value: &Value) -> Result<(), Unfit> {
        match value {
            Value::String(text) => self.line(text),
            Value::Array(items) => items.iter().try_for_each(|item| self.words(item)),
            Value::Object(fields) => fields.values().try_for_each(|field| self.words(field)),
            _ => Ok(()),
        }
    }

    fn line(&self, text: &str) -> Result<(), Unfit> {
        let plain: String = text
            .chars()
            .map(|letter| {
                if matches!(letter, '\n' | '\t') {
                    ' '
                } else {
                    letter
                }
            })
            .collect();
        self.guard.text(&plain).map_err(|_| Unfit::Bypass)?;
        let is_part = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_');
        let reaches = plain.split(|letter: char| !is_part(letter)).any(|word| {
            matches!(
                word,
                "nsenter"
                    | "unshare"
                    | "setns"
                    | "pivot_root"
                    | "chroot"
                    | "mount"
                    | "umount"
                    | "modprobe"
                    | "insmod"
                    | "capsh"
                    | "release_agent"
                    | "core_pattern"
                    | "docker"
                    | "podman"
                    | "ctr"
                    | "nerdctl"
                    | "runc"
                    | "kexec"
            )
        });
        let opens = plain
            .split(' ')
            .any(|word| word.starts_with('-') && Guard::names_no_sign_in(word));
        let is_hidden = plain
            .chars()
            .any(|letter| matches!(letter, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'));
        if reaches || opens || is_hidden {
            return Err(Unfit::Bypass);
        }
        Ok(())
    }
}
