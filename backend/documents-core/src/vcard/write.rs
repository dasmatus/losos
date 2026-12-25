//! One contact written as the lines of a card, in either version.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use base64::Engine;

use super::text::Text;
use super::Contact;

/// Which vCard a file is written as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    V3,
    V4,
}

impl Version {
    /// A label as a `TYPE` parameter.
    fn type_of(self, label: &str) -> String {
        let kind = match label {
            "mobile" => "cell",
            "" => return String::new(),
            word if word.chars().all(|letter| letter.is_ascii_alphanumeric()) => word,
            // A free-form label is a TYPE value of its own only in 4.0's
            // grammar if it is a word; anything else is left out.
            _ => return String::new(),
        };
        match self {
            Version::V4 => format!(";TYPE={kind}"),
            Version::V3 => format!(";TYPE={}", kind.to_ascii_uppercase()),
        }
    }
}

/// One contact to write: the contact, its `UID`, its last change in
/// milliseconds, and its photo as JPEG.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(copy(photo), with(photo), build)]
pub struct Out<'a> {
    contact: &'a Contact,
    uid: &'a str,
    updated_ms: i64,
    photo: Option<&'a [u8]>,
}

impl Out<'_> {
    /// The cards, as one file.
    #[must_use]
    pub fn write(cards: &[Out<'_>], version: Version) -> String {
        let mut out = String::new();
        for card in cards {
            for line in card.lines(version) {
                Text::new(&line).fold(&mut out);
            }
        }
        out
    }

    /// The card's lines, unfolded, `BEGIN` to `END`.
    fn lines(&self, version: Version) -> Vec<String> {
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
        lines.push(format!("FN:{}", Text::new(contact.name()).escape()));
        let name = contact.n();
        lines.push(format!(
            "N:{};{};{};{};{}",
            Text::new(name.family()).escape(),
            Text::new(name.given()).escape(),
            Text::new(name.additional()).escape(),
            Text::new(name.prefix()).escape(),
            Text::new(name.suffix()).escape()
        ));
        if !contact.nickname().is_empty() {
            lines.push(format!(
                "NICKNAME:{}",
                Text::new(contact.nickname()).escape()
            ));
        }
        if !contact.org().is_empty() {
            lines.push(format!("ORG:{}", Text::new(contact.org()).escape()));
        }
        if !contact.title().is_empty() {
            lines.push(format!("TITLE:{}", Text::new(contact.title()).escape()));
        }
    }

    /// How to reach the contact: mail, phones, addresses and pages.
    fn reach(&self, version: Version, lines: &mut Vec<String>) {
        let contact = self.contact;
        for email in contact.emails() {
            let kind = match version {
                Version::V3 => format!(
                    ";TYPE=INTERNET{}",
                    version.type_of(email.label()).replacen(";TYPE=", ",", 1)
                ),
                Version::V4 => version.type_of(email.label()),
            };
            lines.push(format!("EMAIL{kind}:{}", Text::new(email.value()).escape()));
        }
        for phone in contact.phones() {
            let kind = version.type_of(phone.label());
            lines.push(format!("TEL{kind}:{}", Text::new(phone.value()).escape()));
        }
        for address in contact.addresses() {
            let mut street = address.street().splitn(2, '\n');
            let (first, second) = (street.next().unwrap_or(""), street.next().unwrap_or(""));
            lines.push(format!(
                "ADR{}:;{};{};{};{};{};{}",
                version.type_of(address.label()),
                Text::new(second).escape(),
                Text::new(first).escape(),
                Text::new(address.locality()).escape(),
                Text::new(address.region()).escape(),
                Text::new(address.code()).escape(),
                Text::new(address.country()).escape()
            ));
        }
        for url in contact.urls() {
            lines.push(format!(
                "URL{}:{}",
                version.type_of(url.label()),
                url.value()
            ));
        }
    }

    /// The rest: tags, birthday, Matrix, mesh, note and picture.
    fn more(&self, version: Version, lines: &mut Vec<String>) {
        let contact = self.contact;
        if !contact.tags().is_empty() {
            let tags: Vec<String> = contact
                .tags()
                .iter()
                .map(|tag| Text::new(tag).escape())
                .collect();
            lines.push(format!("CATEGORIES:{}", tags.join(",")));
        }
        if !contact.birthday().is_empty() {
            let birthday = match (version, contact.birthday().strip_prefix("--")) {
                // 3.0 has no year-less date: leave it out rather than
                // write one a phone reads as the year 0.
                (Version::V3, Some(_)) => String::new(),
                (Version::V4, Some(md)) => format!("--{}", md.replace('-', "")),
                (_, None) => contact.birthday().clone(),
            };
            if !birthday.is_empty() {
                lines.push(format!("BDAY:{birthday}"));
            }
        }
        if !contact.matrix().is_empty() {
            let uri = format!("matrix:u/{}", contact.matrix().trim_start_matches('@'));
            match version {
                Version::V4 => lines.push(format!("IMPP;PREF=1:{uri}")),
                Version::V3 => {
                    lines.push(format!("IMPP;X-SERVICE-TYPE=Matrix:{uri}"));
                    lines.push(format!("X-MATRIX:{}", contact.matrix()));
                }
            }
        }
        if !contact.mesh().is_empty() {
            lines.push(format!("X-LOSOS-MESH:{}", contact.mesh()));
        }
        if !contact.note().is_empty() {
            lines.push(format!("NOTE:{}", Text::new(contact.note()).escape()));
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
