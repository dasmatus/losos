//! A contact cleaned, from a file and from the page's form alike.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::text::Text;
use super::{Address, Bound, Contact, Labelled, Name};

impl Labelled {
    /// The entries whose value `keep` takes, each value once.
    fn tidy(list: &mut Vec<Labelled>, keep: fn(&str) -> Option<String>) {
        let mut seen = BTreeSet::new();
        list.retain_mut(|entry| {
            entry.label = Text(&entry.label).label();
            match keep(entry.value.trim()) {
                Some(value) if seen.insert(value.to_lowercase()) => {
                    entry.value = value;
                    true
                }
                _ => false,
            }
        });
        list.truncate(Bound::List.size());
    }

    fn email(value: &str) -> Option<String> {
        let value = value.strip_prefix("mailto:").unwrap_or(value).trim();
        (value.contains('@') && !value.contains(char::is_whitespace) && value.len() <= 254)
            .then(|| value.to_string())
    }

    fn phone(value: &str) -> Option<String> {
        let value = value.strip_prefix("tel:").unwrap_or(value).trim();
        (!value.is_empty() && value.chars().any(|letter| letter.is_ascii_digit()))
            .then(|| Text(value).clip(64))
    }

    fn url(value: &str) -> Option<String> {
        (value.starts_with("https://") || value.starts_with("http://"))
            .then(|| Text(value).clip(Bound::Field.size()))
            .filter(|value| !value.contains(char::is_whitespace))
    }
}

impl Name {
    fn tidy(&mut self) {
        for part in [
            &mut self.family,
            &mut self.given,
            &mut self.additional,
            &mut self.prefix,
            &mut self.suffix,
        ] {
            *part = Text(part).field();
        }
    }
}

impl Address {
    fn tidy(&mut self) {
        for part in [
            &mut self.street,
            &mut self.locality,
            &mut self.region,
            &mut self.code,
            &mut self.country,
        ] {
            *part = Text(part).field();
        }
        self.label = Text(&self.label).label();
    }
}

impl Contact {
    /// Clean every field and fill `name` from what the card has, the way a
    /// form's save does too. `false` when nothing is left to call it by.
    pub fn tidy(&mut self) -> bool {
        for field in [
            &mut self.name,
            &mut self.nickname,
            &mut self.org,
            &mut self.title,
            &mut self.uid,
        ] {
            *field = Text(field).field();
        }
        self.n.tidy();
        self.note = Text(self.note.trim()).clip(Bound::Note.size());
        Labelled::tidy(&mut self.emails, Labelled::email);
        Labelled::tidy(&mut self.phones, Labelled::phone);
        Labelled::tidy(&mut self.urls, Labelled::url);
        Contact::clean_tags(&mut self.tags);
        self.addresses.iter_mut().for_each(Address::tidy);
        self.addresses.retain(|address| !address.is_empty());
        self.addresses.truncate(Bound::List.size());
        self.birthday = Contact::birthday(&self.birthday).unwrap_or_default();
        self.matrix = Contact::matrix_id(&self.matrix).unwrap_or_default();
        self.mesh = Contact::mesh_address(&self.mesh).unwrap_or_default();
        if self.name.is_empty() {
            self.name = self.fallback_name();
        }
        !self.name.is_empty()
    }

    /// What to call someone whose card has no name: the first of these.
    fn fallback_name(&self) -> String {
        let joined = Text(&self.n.joined()).clip(Bound::Field.size());
        let choices = [
            joined.as_str(),
            &self.nickname,
            &self.org,
            self.emails.first().map_or("", |email| &email.value),
            self.phones.first().map_or("", |phone| &phone.value),
        ];
        let first = choices.iter().find(|name| !name.is_empty());
        first.map_or_else(String::new, |name| (*name).to_owned())
    }

    /// Clean a contact's tags: trim, collapse whitespace, drop empties and
    /// duplicates (case-insensitively), and bound the list.
    pub fn clean_tags(tags: &mut Vec<String>) {
        let mut seen = BTreeSet::new();
        tags.retain_mut(|tag| {
            let words = tag.split_whitespace().collect::<Vec<_>>().join(" ");
            let clean = Text(&words).clip(Bound::Tag.size());
            if clean.is_empty() || !seen.insert(clean.to_lowercase()) {
                return false;
            }
            *tag = clean;
            true
        });
        tags.truncate(Bound::List.size());
    }
}
