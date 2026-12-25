//! What a package's name and version may look like, so that nothing but one
//! package reaches the sync worker: no flag, no space, no path trick.

/// One package reference, as a runtime takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Package<'a>(&'a str);

impl Package<'_> {
    /// `name` or `@scope/name`, with `@version` after it or not.
    pub(crate) fn is_npm(self) -> bool {
        let named = |part: &str| Self::starts_small(part) && part.bytes().all(Self::is_small);
        let rest = match self.0.strip_prefix('@') {
            Some(scoped) => match scoped.split_once('/') {
                Some((scope, rest)) if named(scope) => rest,
                _ => return false,
            },
            None => self.0,
        };
        let (name, version) = Self::cut(rest, "@");
        named(name) && version.is_none_or(|version| Self::is_version(version, b"._+-"))
    }

    /// `name`, with `==version` after it or not.
    pub(crate) fn is_pip(self) -> bool {
        let (name, version) = Self::cut(self.0, "==");
        name.starts_with(|first: char| first.is_ascii_alphanumeric())
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
            && version.is_none_or(|version| Self::is_version(version, b"._+!-"))
    }

    /// `name` of up to 64 characters, with `@version` after it or not.
    pub(crate) fn is_cargo(self) -> bool {
        let (name, version) = Self::cut(self.0, "@");
        Self::starts_small(name)
            && name.len() <= 64
            && name
                .bytes()
                .all(|byte| Self::is_small(byte) && byte != b'.')
            && version.is_none_or(|version| Self::is_version(version, b"._+-"))
    }

    /// An image's path of up to 201 characters, then its `:tag` and its
    /// `@sha256:` digest, each there or not.
    pub(crate) fn is_image(self) -> bool {
        let (tagged, digest) = Self::cut(self.0, "@");
        let (path, tag) = Self::cut(tagged, ":");
        Self::starts_small(path)
            && path.len() <= 201
            && path
                .bytes()
                .all(|byte| Self::is_small(byte) || byte == b'/')
            && tag.is_none_or(|tag| tag.len() <= 64 && Self::is_version(tag, b"._-"))
            && digest.is_none_or(Self::is_digest)
    }

    fn is_digest(digest: &str) -> bool {
        digest.strip_prefix("sha256:").is_some_and(|hex| {
            hex.len() == 64
                && hex
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
    }

    /// The text before `mark`, and what follows it when it is there.
    fn cut<'t>(text: &'t str, mark: &str) -> (&'t str, Option<&'t str>) {
        text.split_once(mark)
            .map_or((text, None), |(before, after)| (before, Some(after)))
    }

    fn starts_small(name: &str) -> bool {
        name.bytes()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
    }

    fn is_small(byte: u8) -> bool {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
    }

    fn is_version(version: &str, marks: &[u8]) -> bool {
        !version.is_empty()
            && version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || marks.contains(&byte))
    }
}
