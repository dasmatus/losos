//! What becomes of each key a service may have.

/// How the box treats a key of a service.
pub(super) enum ServiceKey {
    /// Passed through as it is.
    Kept,
    /// Dropped without a word: it means nothing on the host network of one
    /// box, or the box sets it itself.
    Dropped,
    /// Read and checked, or refused.
    Read,
}

impl ServiceKey {
    /// How `key` is treated in an app, or in a service of the Store, which
    /// may run as a user of its image.
    pub(super) fn of(key: &str, of_the_store: bool) -> Self {
        match key {
            "user" if of_the_store => Self::Read,
            "image" | "command" | "entrypoint" | "working_dir" | "read_only" | "depends_on"
            | "stop_signal" | "stop_grace_period" | "init" | "platform" | "pull_policy"
            | "shm_size" | "stdin_open" | "tty" => Self::Kept,
            "container_name" | "hostname" | "domainname" | "networks" | "deploy" | "logging"
            | "mem_limit" | "memswap_limit" | "mem_reservation" | "cpus" | "cpu_shares"
            | "cpu_quota" | "cpuset" | "ulimits" | "user" | "scale" | "profiles" | "dns"
            | "dns_search" | "mac_address" => Self::Dropped,
            extension if extension.starts_with("x-") => Self::Dropped,
            _ => Self::Read,
        }
    }
}
