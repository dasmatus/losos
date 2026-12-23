//! Reading a `PROPFIND` answer: one [`Listed`] for each `d:response`.

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::NsReader;

use super::tree::There;

/// One response: the address it is about, and what it says of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Listed {
    pub(super) href: String,
    /// `oc:id`: the entry's number and the cloud it is in.
    pub(super) id: String,
    pub(super) there: There,
}

/// The reader.
pub(super) struct Multistatus;

impl Multistatus {
    /// What is asked for.
    pub(super) fn question() -> &'static str {
        "<?xml version=\"1.0\"?><d:propfind xmlns:d=\"DAV:\" \
         xmlns:oc=\"http://owncloud.org/ns\"><d:prop><d:resourcetype/><d:getetag/>\
         <d:getcontentlength/><d:getlastmodified/><oc:id/><oc:checksums/></d:prop></d:propfind>"
    }

    pub(super) fn read(text: &str) -> Result<Vec<Listed>, quick_xml::Error> {
        let mut reader = NsReader::from_str(text);
        let mut all = Vec::new();
        let mut listed = Listed::default();
        let mut said = String::new();
        loop {
            match reader.read_resolved_event()? {
                (_, Event::Eof) => return Ok(all),
                (space, Event::Start(tag)) => {
                    said.clear();
                    match Multistatus::known(&space, tag.local_name().as_ref()) {
                        "response" => listed = Listed::default(),
                        "collection" => listed.there.folder = true,
                        _ => {}
                    }
                }
                (space, Event::Empty(tag)) => {
                    if Multistatus::known(&space, tag.local_name().as_ref()) == "collection" {
                        listed.there.folder = true;
                    }
                }
                (_, Event::Text(piece)) => said.push_str(&piece),
                (_, Event::GeneralRef(entity)) => said.push_str(&Multistatus::entity(&entity)?),
                (space, Event::End(tag)) => {
                    match Multistatus::known(&space, tag.local_name().as_ref()) {
                        "response" => all.push(std::mem::take(&mut listed)),
                        name => Multistatus::keep(&mut listed, name, said.trim()),
                    }
                    said.clear();
                }
                _ => {}
            }
        }
    }

    /// The element's local name, when it is `WebDAV`'s or the cloud's.
    fn known<'a>(space: &ResolveResult<'_>, name: &'a str) -> &'a str {
        match space {
            ResolveResult::Bound(bound)
                if matches!(bound.as_ref(), "DAV:" | "http://owncloud.org/ns") =>
            {
                name
            }
            _ => "",
        }
    }

    fn entity(entity: &quick_xml::events::BytesRef<'_>) -> Result<String, quick_xml::Error> {
        if let Some(letter) = entity.resolve_char_ref()? {
            return Ok(letter.to_string());
        }
        Ok(quick_xml::escape::resolve_predefined_entity(entity)
            .unwrap_or_default()
            .to_string())
    }

    fn keep(listed: &mut Listed, name: &str, said: &str) {
        match name {
            "href" => listed.href = said.to_string(),
            "id" => listed.id = said.to_string(),
            "getetag" => listed.there.etag = said.trim_matches('"').to_string(),
            "getcontentlength" => listed.there.size = said.parse().unwrap_or_default(),
            "getlastmodified" => {
                listed.there.modified = chrono::DateTime::parse_from_rfc2822(said)
                    .ok()
                    .and_then(|time| u64::try_from(time.timestamp()).ok())
                    .unwrap_or_default();
            }
            "checksum" => {
                listed.there.sha1 = said
                    .split_whitespace()
                    .find_map(|sum| sum.strip_prefix("SHA1:"))
                    .map(str::to_ascii_lowercase);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listing_is_read_whatever_its_prefixes() {
        let answer = "<x:multistatus xmlns:x=\"DAV:\" xmlns:o=\"http://owncloud.org/ns\">\
            <x:response><x:href>/remote.php/dav/files/eva/A%20&amp;%20B/</x:href><x:propstat><x:prop>\
            <x:resourcetype><x:collection/></x:resourcetype><x:getetag>\"6f1\"</x:getetag>\
            <o:id>00000007abc</o:id></x:prop></x:propstat></x:response>\
            <x:response><x:href>/remote.php/dav/files/eva/n.md</x:href><x:propstat><x:prop>\
            <x:resourcetype/><x:getetag>\"6f2\"</x:getetag><x:getcontentlength>12</x:getcontentlength>\
            <x:getlastmodified>Tue, 22 Dec 2026 16:00:00 GMT</x:getlastmodified>\
            <o:checksums><o:checksum>SHA1:0ABC</o:checksum></o:checksums>\
            </x:prop></x:propstat></x:response></x:multistatus>";
        let all = Multistatus::read(answer).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].href, "/remote.php/dav/files/eva/A%20&%20B/");
        assert!(all[0].there.folder);
        assert_eq!(
            (all[0].id.as_str(), all[0].there.etag.as_str()),
            ("00000007abc", "6f1")
        );
        let there = &all[1].there;
        assert!(!there.folder);
        assert_eq!((there.size, there.modified), (12, 1_797_955_200));
        assert_eq!(there.sha1.as_deref(), Some("0abc"));
    }
}
