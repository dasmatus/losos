//! What a job's containers are called. The pm plugin answers only for names
//! that start with `lci-`.

use alloc::format;
use alloc::string::String;

/// The names of one job and of its containers.
pub struct Names;

impl Names {
    /// A short, stable name for a job: `lci-` and ten hex digits of its id.
    #[must_use]
    pub fn of_job(id: &str) -> String {
        // FNV-1a: no dependency, and the same id always gives the same name.
        let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
        format!("lci-{:010x}", hash & 0xff_ffff_ffff)
    }

    /// A service's label as part of a container name.
    pub(super) fn label(name: &str) -> String {
        let label: String = name
            .chars()
            .map(|symbol| {
                if symbol.is_ascii_alphanumeric() || symbol == '-' || symbol == '_' {
                    symbol.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .take(30)
            .collect();
        if label.is_empty() {
            "service".into()
        } else {
            label
        }
    }

    /// The key of the service `name` in the document, and in its container.
    pub(super) fn service_key(name: &str) -> String {
        format!("s-{}", Self::label(name))
    }

    /// The container the job's service `name` runs in.
    #[must_use]
    pub fn service(job: &str, name: &str) -> String {
        Self::container(job, &Self::service_key(name))
    }

    /// The job's `number`th container action, as its log file is called.
    #[must_use]
    pub fn action(number: u32) -> String {
        format!("a{number}")
    }

    /// The image built for that action.
    #[must_use]
    pub fn image(job: &str, number: u32) -> String {
        format!("localhost/{}", Self::container(job, &Self::action(number)))
    }

    /// The jobs' containers among those the plugin lists, one a line.
    pub fn of_jobs(listed: &str) -> impl Iterator<Item = &str> {
        listed
            .lines()
            .map(str::trim)
            .filter(|name| name.starts_with("lci-"))
    }

    /// The container called `what` of the job named `job`.
    #[must_use]
    pub fn container(job: &str, what: &str) -> String {
        format!("{job}-{what}")
    }
}
