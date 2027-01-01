//! A greeting, a thank-you or "how are you" on its own. The box's small
//! model answers those with nonsense when it reads the rules of a real
//! question first, so they get a short prompt and no tools.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What a person said, when it may be small talk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmallTalk(Vec<String>);

impl SmallTalk {
    /// Whether `text` is small talk and nothing more, the assistant's own
    /// name aside.
    #[must_use]
    pub fn is(text: &str) -> bool {
        let words = Self::words(text);
        let opening = words.0.iter().take_while(|word| Self::greets(word)).count();
        let rest = words.0[opening..].join(" ");
        !words.0.is_empty() && (rest.is_empty() || Self::asks_after(&rest))
    }

    /// What an assistant called `who` is told before it answers small talk.
    #[must_use]
    pub fn prompt(who: &str, language: &str, persona: &str) -> String {
        let prompt = format!(
            "You are {who}, the assistant on a person's own LosOS box. They just said hello or \
made small talk in a chat. Reply in {language} with one short, friendly sentence, and ask what \
they need, like this: \"{}\"",
            Self::example(language)
        );
        if persona.trim().is_empty() {
            return prompt;
        }
        format!("{prompt}\n{persona}")
    }

    /// Without one, the small model makes up Slovak words.
    fn example(language: &str) -> &'static str {
        match language {
            "Slovak" => "Ahoj! S čím ti môžem pomôcť?",
            "German" => "Hallo! Was kann ich für dich tun?",
            _ => "Hey! What can I do for you?",
        }
    }

    /// The words, lowercase, without signs and without `@names`.
    fn words(text: &str) -> Self {
        let bare = text
            .split_whitespace()
            .filter(|word| !word.starts_with('@'))
            .map(|word| {
                word.chars()
                    .filter(|sign| sign.is_alphanumeric())
                    .flat_map(char::to_lowercase)
                    .collect::<String>()
            });
        Self(bare.filter(|word| !word.is_empty()).collect())
    }

    fn greets(word: &str) -> bool {
        matches!(
            word,
            "yo" | "hi"
                | "hey"
                | "hello"
                | "hiya"
                | "howdy"
                | "sup"
                | "there"
                | "good"
                | "morning"
                | "afternoon"
                | "evening"
                | "night"
                | "thanks"
                | "thank"
                | "you"
                | "thx"
                | "cheers"
                | "bye"
                | "ahoj"
                | "ahojte"
                | "čau"
                | "cau"
                | "čauko"
                | "nazdar"
                | "servus"
                | "zdravím"
                | "dobrý"
                | "dobry"
                | "deň"
                | "den"
                | "dobré"
                | "dobre"
                | "ráno"
                | "rano"
                | "večer"
                | "vecer"
                | "dobrú"
                | "noc"
                | "ďakujem"
                | "dakujem"
                | "vďaka"
                | "vdaka"
                | "diki"
                | "hallo"
                | "moin"
                | "guten"
                | "tag"
                | "morgen"
                | "abend"
                | "gute"
                | "nacht"
                | "danke"
                | "tschüss"
                | "losos"
        )
    }

    fn asks_after(rest: &str) -> bool {
        matches!(
            rest,
            "how are you"
                | "how are you doing"
                | "hows it going"
                | "how is it going"
                | "whats up"
                | "ako sa máš"
                | "ako sa mas"
                | "ako sa máte"
                | "ako sa mate"
                | "čo robíš"
                | "co robis"
                | "wie gehts"
                | "wie geht es dir"
                | "wie geht es ihnen"
        )
    }
}

#[cfg(test)]
mod tests;
