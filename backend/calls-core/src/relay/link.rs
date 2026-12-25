//! How long the QUIC link to the edge waits, and for what.

use core::time::Duration;

use super::Relay;

impl Relay {
    /// The name the box asks for. The certificate is pinned by its hash, so
    /// the name only has to be well formed.
    #[must_use]
    pub const fn server_name() -> &'static str {
        "losos-calls-relay"
    }

    /// Keep-alives go well inside [`Self::idle_lasts`], so a quiet call
    /// holds the connection.
    #[must_use]
    pub const fn keep_alive() -> Duration {
        Duration::from_secs(5)
    }

    /// An edge that says nothing for this long is gone.
    #[must_use]
    pub const fn idle_lasts() -> Duration {
        Duration::from_secs(20)
    }

    /// The edge answers the hello within this.
    #[must_use]
    pub const fn answer_within() -> Duration {
        Duration::from_secs(10)
    }

    /// The most of the edge's answer read.
    #[must_use]
    pub const fn max_answer() -> usize {
        64 * 1024
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_link_outlives_two_lost_keep_alives() {
        assert!(Relay::keep_alive() * 3 < Relay::idle_lasts());
    }

    #[test]
    fn the_name_is_one_a_client_may_ask_for() {
        let name = Relay::server_name();
        assert!(name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'-'));
    }
}
