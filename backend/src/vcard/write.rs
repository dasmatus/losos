//! One contact written as the lines of a card, in either version.

use super::{escape, type_of, Out, Version};
use base64::Engine;

impl Out<'_> {
    /// The card's lines, unfolded, `BEGIN` to `END`.
    pub(super) fn lines(&self, version: Version) -> Vec<String> {
        let mut lines: Vec<String> = vec![
            "BEGIN:VCARD".into(),
            match version {
                Version::V3 => "VERSION:3.0".into(),
                Version::V4 => "VERSION:4.0".into(),
            },
        ];
        if version == Version::V4 {
            lines.push("KIND:individual".into());
        }
        self.who(&mut lines);
        self.reach(version, &mut lines);
        self.more(version, &mut lines);
        lines.push(format!("UID:{}", self.uid));
        if let Some(rev) = chrono::DateTime::from_timestamp_millis(self.updated_ms) {
            lines.push(format!("REV:{}", rev.format("%Y%m%dT%H%M%SZ")));
        }
        lines.push("END:VCARD".into());
        lines
    }

    /// Who the contact is: the names, the organisation and the title.
    fn who(&self, lines: &mut Vec<String>) {
        let contact = self.contact;
        lines.push(format!("FN:{}", escape(&contact.name)));
        let name = &contact.n;
        lines.push(format!(
            "N:{};{};{};{};{}",
            escape(&name.family),
            escape(&name.given),
            escape(&name.additional),
            escape(&name.prefix),
            escape(&name.suffix)
        ));
        if !contact.nickname.is_empty() {
            lines.push(format!("NICKNAME:{}", escape(&contact.nickname)));
        }
        if !contact.org.is_empty() {
            lines.push(format!("ORG:{}", escape(&contact.org)));
        }
        if !contact.title.is_empty() {
            lines.push(format!("TITLE:{}", escape(&contact.title)));
        }
    }

    /// How to reach the contact: mail, phones, addresses and pages.
    fn reach(&self, version: Version, lines: &mut Vec<String>) {
        let contact = self.contact;
        for email in &contact.emails {
            let kind = match version {
                Version::V3 => format!(
                    ";TYPE=INTERNET{}",
                    type_of(&email.label, version).replacen(";TYPE=", ",", 1)
                ),
                Version::V4 => type_of(&email.label, version),
            };
            lines.push(format!("EMAIL{kind}:{}", escape(&email.value)));
        }
        for phone in &contact.phones {
            let kind = type_of(&phone.label, version);
            lines.push(format!("TEL{kind}:{}", escape(&phone.value)));
        }
        for address in &contact.addresses {
            let mut street = address.street.splitn(2, '\n');
            let (first, second) = (street.next().unwrap_or(""), street.next().unwrap_or(""));
            lines.push(format!(
                "ADR{}:;{};{};{};{};{};{}",
                type_of(&address.label, version),
                escape(second),
                escape(first),
                escape(&address.locality),
                escape(&address.region),
                escape(&address.code),
                escape(&address.country)
            ));
        }
        for url in &contact.urls {
            lines.push(format!("URL{}:{}", type_of(&url.label, version), url.value));
        }
    }

    /// The rest: tags, birthday, Matrix, mesh, note and picture.
    fn more(&self, version: Version, lines: &mut Vec<String>) {
        let contact = self.contact;
        if !contact.tags.is_empty() {
            let tags: Vec<String> = contact.tags.iter().map(|tag| escape(tag)).collect();
            lines.push(format!("CATEGORIES:{}", tags.join(",")));
        }
        if !contact.birthday.is_empty() {
            let birthday = match (version, contact.birthday.strip_prefix("--")) {
                // 3.0 has no year-less date: leave it out rather than
                // write one a phone reads as the year 0.
                (Version::V3, Some(_)) => String::new(),
                (Version::V4, Some(md)) => format!("--{}", md.replace('-', "")),
                (_, None) => contact.birthday.clone(),
            };
            if !birthday.is_empty() {
                lines.push(format!("BDAY:{birthday}"));
            }
        }
        if !contact.matrix.is_empty() {
            let uri = format!("matrix:u/{}", contact.matrix.trim_start_matches('@'));
            match version {
                Version::V4 => lines.push(format!("IMPP;PREF=1:{uri}")),
                Version::V3 => {
                    lines.push(format!("IMPP;X-SERVICE-TYPE=Matrix:{uri}"));
                    lines.push(format!("X-MATRIX:{}", contact.matrix));
                }
            }
        }
        if !contact.mesh.is_empty() {
            lines.push(format!("X-LOSOS-MESH:{}", contact.mesh));
        }
        if !contact.note.is_empty() {
            lines.push(format!("NOTE:{}", escape(&contact.note)));
        }
        if let Some(jpeg) = self.photo {
            let b64 = base64::engine::general_purpose::STANDARD.encode(jpeg);
            match version {
                Version::V4 => lines.push(format!("PHOTO:data:image/jpeg;base64,{b64}")),
                Version::V3 => lines.push(format!("PHOTO;ENCODING=b;TYPE=JPEG:{b64}")),
            }
        }
    }
}
