//! Reading a `PROPFIND` answer: one [`Listed`] for each `d:response`.

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::NsReader;

use super::tree::There;

/// One response: the address it is about, and what it says of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(id, there))]
pub(super) struct Listed {
    href: String,
    /// `oc:id`: the entry's number and the cloud it is in.
    id: String,
    there: There,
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
                        "collection" => listed.there.set_folder(true),
                        _ => {}
                    }
                }
                (space, Event::Empty(tag)) => {
                    if Multistatus::known(&space, tag.local_name().as_ref()) == "collection" {
                        listed.there.set_folder(true);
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
            "getetag" => listed.there.set_etag(said.trim_matches('"').to_string()),
            "getcontentlength" => listed.there.set_size(said.parse().unwrap_or_default()),
            "getlastmodified" => {
                listed.there.set_modified(
                    chrono::DateTime::parse_from_rfc2822(said)
                        .ok()
                        .and_then(|time| u64::try_from(time.timestamp()).ok())
                        .unwrap_or_default(),
                );
            }
            "checksum" => {
                listed.there.set_sha1(
                    said.split_whitespace()
                        .find_map(|sum| sum.strip_prefix("SHA1:"))
                        .map(str::to_ascii_lowercase),
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
