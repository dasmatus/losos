//! speedrun's own protocol beside git's.

use super::Service;

/// What `speedrun serve` is asked to do: one of three, never request data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Refs,
    Upload,
    Receive,
}

impl Verb {
    /// The word on speedrun's command line.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Verb::Refs => "refs",
            Verb::Upload => "upload",
            Verb::Receive => "receive",
        }
    }

    /// The call that answers a git service.
    #[must_use]
    pub fn of(service: Service) -> Verb {
        match service {
            Service::UploadPack => Verb::Upload,
            Service::ReceivePack => Verb::Receive,
        }
    }

    /// The content type of an upload or a receive, both ways.
    #[must_use]
    pub fn content_type() -> &'static str {
        "application/x-speedrun"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speedrun_is_asked_one_of_three_words() {
        let words = [Verb::Refs, Verb::Upload, Verb::Receive].map(Verb::word);
        assert_eq!(words, ["refs", "upload", "receive"]);
        assert_eq!(Verb::of(Service::UploadPack), Verb::Upload);
        assert_eq!(Verb::of(Service::ReceivePack), Verb::Receive);
    }
}
