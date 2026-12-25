//! Which of the shim's environment variables the agent gets.

/// The rule for an environment variable.
pub struct Environment;

impl Environment {
    /// Whether `name` means the same in the machine. What tells of the
    /// edge's own programs, sessions and services stays there.
    #[must_use]
    pub fn travels(name: &str) -> bool {
        let own = matches!(
            name,
            "PATH"
                | "HOME"
                | "USER"
                | "LOGNAME"
                | "SHELL"
                | "PWD"
                | "OLDPWD"
                | "SHLVL"
                | "_"
                | "MAIL"
                | "HOSTNAME"
                | "TMPDIR"
                | "TMP"
                | "TEMP"
                | "XDG_RUNTIME_DIR"
                | "XDG_DATA_DIRS"
                | "XDG_CONFIG_DIRS"
                | "XDG_CACHE_HOME"
                | "DISPLAY"
                | "WAYLAND_DISPLAY"
                | "NODE_OPTIONS"
                | "NODE_PATH"
                | "INVOCATION_ID"
                | "JOURNAL_STREAM"
                | "NOTIFY_SOCKET"
                | "SYSTEMD_EXEC_PID"
                | "MANAGERPID"
                | "LOCALE_ARCHIVE"
                | "TZDIR"
                | "SSL_CERT_FILE"
                | "SSL_CERT_DIR"
                | "NODE_EXTRA_CA_CERTS"
                | "GIT_SSH"
                | "GIT_SSH_COMMAND"
                | "CREDENTIALS_DIRECTORY"
                | "STATE_DIRECTORY"
                | "RUNTIME_DIRECTORY"
                | "CACHE_DIRECTORY"
                | "LOGS_DIRECTORY"
                | "CONFIGURATION_DIRECTORY"
        );
        let family = [
            "LD_",
            "NIX_",
            // Settings that keep the edge's own git from running a project's.
            "GIT_CONFIG_",
            "LOSOS_",
            "SSH_",
            "DBUS_",
            "LISTEN_",
            "MEMORY_PRESSURE_",
        ]
        .iter()
        .any(|family| name.starts_with(family));
        !own && !family && !name.is_empty() && !name.contains(['=', '\0'])
    }
}
