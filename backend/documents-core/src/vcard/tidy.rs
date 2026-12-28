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
            entry.set_label(Text::new(entry.label()).label());
            match keep(entry.value().trim()) {
                Some(value) if seen.insert(value.to_lowercase()) => {
                    entry.set_value(value);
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
            .then(|| Text::new(value).clip(64))
    }

    fn url(value: &str) -> Option<String> {
        (value.starts_with("https://") || value.starts_with("http://"))
            .then(|| Text::new(value).clip(Bound::Field.size()))
            .filter(|value| !value.contains(char::is_whitespace))
    }
}

impl Name {
    fn tidy(&mut self) {
        let fields: [fn(&mut Self) -> &mut String; 5] = [
            Self::family_mut,
            Self::given_mut,
            Self::additional_mut,
            Self::prefix_mut,
            Self::suffix_mut,
        ];
        for field in fields {
            let part = field(self);
            *part = Text::new(part).field();
        }
    }
}

impl Address {
    fn tidy(&mut self) {
        let fields: [fn(&mut Self) -> &mut String; 5] = [
            Self::street_mut,
            Self::locality_mut,
            Self::region_mut,
            Self::code_mut,
            Self::country_mut,
        ];
        for field in fields {
            let part = field(self);
            *part = Text::new(part).field();
        }
        self.set_label(Text::new(self.label()).label());
    }
}

impl Contact {
    /// Clean every field and fill `name` from what the card has, the way a
    /// form's save does too. `false` when nothing is left to call it by.
    pub fn tidy(&mut self) -> bool {
        let fields: [fn(&mut Self) -> &mut String; 5] = [
            Self::name_mut,
            Self::nickname_mut,
            Self::org_mut,
            Self::title_mut,
            Self::uid_mut,
        ];
        for field in fields {
            let field = field(self);
            *field = Text::new(field).field();
        }
        self.n_mut().tidy();
        self.set_note(Text::new(self.note().trim()).clip(Bound::Note.size()));
        Labelled::tidy(self.emails_mut(), Labelled::email);
        Labelled::tidy(self.phones_mut(), Labelled::phone);
        Labelled::tidy(self.urls_mut(), Labelled::url);
        Contact::clean_tags(self.tags_mut());
        self.addresses_mut().iter_mut().for_each(Address::tidy);
        self.addresses_mut().retain(|address| !address.is_empty());
        self.addresses_mut().truncate(Bound::List.size());
        self.set_birthday(Contact::birthday_of(self.birthday()).unwrap_or_default());
        self.set_matrix(Contact::matrix_id(self.matrix()).unwrap_or_default());
        self.set_mesh(Contact::mesh_address(self.mesh()).unwrap_or_default());
        if self.name().is_empty() {
            self.set_name(self.fallback_name());
        }
        !self.name().is_empty()
    }

    /// What to call someone whose card has no name: the first of these.
    fn fallback_name(&self) -> String {
        let joined = Text::new(&self.n().joined()).clip(Bound::Field.size());
        let choices = [
            joined.as_str(),
            self.nickname(),
            self.org(),
            self.emails().first().map_or("", |email| email.value()),
            self.phones().first().map_or("", |phone| phone.value()),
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
            let clean = Text::new(&words).clip(Bound::Tag.size());
            if clean.is_empty() || !seen.insert(clean.to_lowercase()) {
                return false;
            }
            *tag = clean;
            true
        });
        tags.truncate(Bound::List.size());
    }
}
