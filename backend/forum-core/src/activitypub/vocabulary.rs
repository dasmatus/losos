/// The names `ActivityPub` gives to things, spelled as servers expect them.
#[derive(Clone, Copy)]
pub enum Vocabulary {
    /// The media type of every activity and actor.
    ActivityJson,
    /// The JSON-LD media type some servers send instead.
    LdJson,
    /// The audience that means everyone.
    Public,
}

impl Vocabulary {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Vocabulary::ActivityJson => "application/activity+json",
            Vocabulary::LdJson => {
                "application/ld+json; profile=\"https://www.w3.org/ns/activitystreams\""
            }
            Vocabulary::Public => "https://www.w3.org/ns/activitystreams#Public",
        }
    }

    /// Whether an `Accept` header asks for `ActivityPub` rather than a page.
    #[must_use]
    pub fn wanted(accept: &str) -> bool {
        accept.contains("application/activity+json") || accept.contains("application/ld+json")
    }
}

/// The largest document read from another server.
#[derive(Clone, Copy)]
pub enum Document {
    Largest,
}

impl Document {
    #[must_use]
    pub fn bytes(self) -> usize {
        match self {
            Document::Largest => 256 * 1024,
        }
    }
}
