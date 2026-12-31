//! How well each passage answers a question: BM25 over the question's words,
//! with the page's title and the heading counted as more of the text.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::book::{Handbook, Page, Passage};
use crate::question::Question;
use crate::{Found, Language, Part};

mod score;
use score::{Limit, Score, Weight};

/// One passage and how often it has each wanted word.
struct Counted<'book> {
    page: &'book Page,
    passage: &'book Passage,
    /// In the order of [`Question::wanted`].
    counts: Vec<u32>,
    length: u32,
    /// The share of the page's title the question names.
    title: f64,
}

/// A question held against every passage.
pub(crate) struct Ranking<'book> {
    language: Language,
    question: Question,
    passages: Vec<Counted<'book>>,
}

impl<'book> Ranking<'book> {
    pub(crate) fn of(book: &'book Handbook, text: &str, language: Language) -> Self {
        let question = Question::of(text, language);
        let mut passages = Vec::new();
        // A question of filler alone ("summarise this") reads nothing.
        if !question.words().is_empty() {
            for page in book.pages() {
                let title: Vec<String> = Question::stems(page.title(), language).collect();
                for passage in page.passages() {
                    passages.push(Counted::of(page, passage, &title, &question, language));
                }
            }
        }
        Self {
            language,
            question,
            passages,
        }
    }

    /// The best passages, if they answer the question at all.
    pub(crate) fn found(&self) -> Option<Found> {
        let rarity = self.rarity();
        let average = self.average_length();
        let mut scored: Vec<(Score, &Counted<'_>)> = self
            .passages
            .iter()
            .map(|one| (self.score(one, &rarity, average), one))
            .filter(|(score, _)| score.answers(self.question.names_the_box()))
            .collect();
        scored.sort_by(|(one, _), (other, _)| other.total().total_cmp(&one.total()));
        let least = scored.first()?.0.total() * Weight::NextBest.value();
        let mut left = Limit::Letters as usize;
        let mut parts = Vec::new();
        for (score, one) in scored.into_iter().take(Limit::Parts as usize) {
            let letters = one.passage.text().chars().count();
            if score.total() < least || letters > left {
                break;
            }
            left -= letters;
            parts.push(one.part());
        }
        (!parts.is_empty()).then(|| Found::new(self.language, parts))
    }

    /// How much each wanted word tells: a rare one more than a common one.
    fn rarity(&self) -> Vec<f64> {
        let mut with = vec![0_u32; self.question.wanted().count()];
        for one in &self.passages {
            for (total, count) in with.iter_mut().zip(&one.counts) {
                *total += u32::from(*count > 0);
            }
        }
        let all = f64::from(u32::try_from(self.passages.len()).unwrap_or(u32::MAX));
        with.into_iter()
            .map(|holding| {
                let holding = f64::from(holding);
                libm::log(1.0 + (all - holding + 0.5) / (holding + 0.5))
            })
            .collect()
    }

    fn average_length(&self) -> f64 {
        let words: f64 = self.passages.iter().map(|one| f64::from(one.length)).sum();
        let passages = u32::try_from(self.passages.len()).unwrap_or(u32::MAX);
        (words / f64::from(passages.max(1))).max(1.0)
    }

    fn score(&self, one: &Counted<'_>, rarity: &[f64], average: f64) -> Score {
        let words = self.question.words().len();
        let length = f64::from(one.length) / average;
        let mut covered = 0.0;
        let mut total = 0.0;
        let mut matched = 0_u32;
        for (count, rarity) in one.counts.iter().zip(rarity) {
            if *count > 0 {
                let count = f64::from(*count);
                covered += rarity;
                total += rarity * Weight::word(count, length);
                matched += 1;
            }
        }
        if matched > 0 {
            total += one.title * Weight::Title.value();
            if one.passage.heading().is_empty() {
                total += Weight::Opening.value();
            }
        }
        let asked: f64 = rarity.iter().take(words).sum();
        let coverage = (covered / asked.max(f64::MIN_POSITIVE)).min(1.0);
        Score::new(total * coverage, coverage, matched, one.title > 0.0)
    }
}

impl<'book> Counted<'book> {
    fn of(
        page: &'book Page,
        passage: &'book Passage,
        title: &[String],
        question: &Question,
        language: Language,
    ) -> Self {
        let mut counts = vec![0_u32; question.wanted().count()];
        let mut length = 0;
        for word in Question::stems(passage.text(), language) {
            length += 1;
            Self::add(&mut counts, question, &word, 1);
        }
        let heading: Vec<String> = Question::stems(passage.heading(), language).collect();
        for words in [title, &heading] {
            for (at, word) in words.iter().enumerate() {
                if !words[..at].contains(word) {
                    Self::add(&mut counts, question, word, Weight::heading());
                }
            }
        }
        let named = title
            .iter()
            .filter(|word| question.wanted().any(|wanted| wanted == *word))
            .count();
        let share = |count: usize| f64::from(u32::try_from(count).unwrap_or(u32::MAX));
        Self {
            page,
            passage,
            counts,
            length,
            title: share(named) / share(title.len().max(1)),
        }
    }

    fn add(counts: &mut [u32], question: &Question, word: &str, times: u32) {
        if let Some(at) = question.wanted().position(|wanted| wanted == word) {
            counts[at] += times;
        }
    }

    fn part(&self) -> Part {
        let title = if self.passage.heading().is_empty() {
            self.page.title().clone()
        } else {
            format!("{} › {}", self.page.title(), self.passage.heading())
        };
        let mut href = format!("/handbook/{}", self.page.path());
        if !self.passage.id().is_empty() {
            href.push('#');
            href.push_str(self.passage.id());
        }
        Part::new(title, href, self.passage.text().clone())
    }
}

#[cfg(test)]
mod tests;
