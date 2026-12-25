//! The address a knowledge base gets from its name.

/// The address a knowledge base gets from its name.
pub struct Slugs;

impl Slugs {
    /// A site's address name from its title: lower case ASCII letters, digits
    /// and dashes, at most 48 of them.
    pub fn slug_for(title: &str) -> String {
        let mut out = String::new();
        for c in title.chars().flat_map(Slugs::fold) {
            if c.is_ascii_alphanumeric() {
                out.push(c.to_ascii_lowercase());
            } else if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
        }
        let out: String = out.trim_matches('-').chars().take(48).collect();
        let out = out.trim_end_matches('-').to_owned();
        if out.is_empty() {
            "notes".into()
        } else {
            out
        }
    }

    /// Accented letters to their plain ones, for the address.
    pub(super) fn fold(letter: char) -> Vec<char> {
        let accented = "áàâäãåāăąçćčďđéèêëēėęěíìîïīįľĺłñńňóòôöõøōőŕřśšşťţúùûüūůűųýÿžźż";
        let plain = "aaaaaaaaacccddeeeeeeeeiiiiiilllnnnoooooooorrsssttuuuuuuuuyyzzz";
        if letter == 'ß' {
            return vec!['s', 's'];
        }
        match accented
            .chars()
            .position(|f| f == letter.to_lowercase().next().unwrap_or(letter))
        {
            Some(i) => plain.chars().nth(i).into_iter().collect(),
            None => vec![letter],
        }
    }

    /// A slug is ours to serve: what [`slug_for`] makes, nothing else.
    pub(super) fn valid_slug(slug: &str) -> bool {
        !slug.is_empty()
            && slug.len() <= 52
            && slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !slug.starts_with('-')
    }
}
