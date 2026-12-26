//! The pieces of markup: tags with what is in them, and the prose between.

use super::{Dialect, Mode, Reader};
use crate::token::Shape;

impl Reader<'_> {
    pub(super) fn open_tag(&mut self, at: usize) -> usize {
        let closing = self.rest(at + 1).starts_with('/');
        self.modes.push(Mode::Tag { closing });
        let end = self.push(Shape::Sign('<'), at, at + 1);
        self.mark_zone(end);
        if closing {
            self.push(Shape::Sign('/'), end, end + 1)
        } else {
            end
        }
    }

    pub(super) fn tag(&mut self, at: usize, closing: bool) -> usize {
        let rest = self.rest(at);
        let Some(letter) = rest.chars().next() else {
            return at;
        };
        let after = at + letter.len_utf8();
        match letter {
            _ if letter.is_whitespace() => after,
            '"' | '\'' => self.quoted(at, letter, false),
            '{' => {
                self.push(Shape::Sign('{'), at, after);
                self.enter(Mode::Code, after);
                after
            }
            '>' => {
                self.push(Shape::Sign('>'), at, after);
                self.close_tag(after, closing)
            }
            // The tag before was never ended.
            '<' => {
                self.leave(at);
                self.open_tag(at)
            }
            _ if Self::starts_word(letter) => {
                let named = |letter| Self::in_word(letter) || matches!(letter, '-' | ':' | '.');
                self.push(Shape::Word, at, at + Self::run(rest, named))
            }
            _ => self.push(Shape::Sign(letter), at, after),
        }
    }

    /// After the `>` of a tag: its children in a script, the prose again in
    /// markup, which need not be closed.
    fn close_tag(&mut self, at: usize, closing: bool) -> usize {
        let before = self.tokens.iter().rev().nth(1);
        let alone = !closing && before.is_some_and(|token| token.is('/'));
        self.leave(at);
        if matches!(self.dialect, Dialect::Html | Dialect::Mdx) {
            return if closing || alone { at } else { self.raw(at) };
        }
        if closing && self.mode() == Mode::Prose {
            self.leave(at);
        } else if !closing && !alone {
            self.enter(Mode::Prose, at);
        }
        at
    }

    /// Past the content of a `<script>` or `<style>`, which is no markup.
    fn raw(&mut self, at: usize) -> usize {
        let open = self.tokens.iter().rposition(|token| token.is('<'));
        let name = open.and_then(|open| self.token(open + 1));
        let name = name.map_or_default(|name| name.text());
        let end = match name {
            "script" => self.rest(at).find("</script"),
            "style" => self.rest(at).find("</style"),
            _ => return at,
        };
        let end = end.map_or(self.text.len(), |end| at + end);
        if name == "script" {
            self.scripts.push(at..end);
        } else {
            self.styles.push(at..end);
        }
        end
    }

    /// What stands between tags, up to the next one. A script's children may
    /// hold code in braces; code samples of a page are passed over.
    pub(super) fn prose(&mut self, at: usize) -> usize {
        let rest = self.rest(at);
        if self.dialect == Dialect::Html && rest.starts_with("<!--") {
            let end = at + rest.find("-->").map_or(rest.len(), |end| end + 3);
            self.quiet.push(at..end);
            return end;
        }
        let jsx = self.dialect == Dialect::Jsx;
        let mdx = self.dialect == Dialect::Mdx;
        match rest.chars().next() {
            Some('<') => self.open_tag(at),
            Some('{') if jsx => {
                self.push(Shape::Sign('{'), at, at + 1);
                self.enter(Mode::Code, at + 1);
                at + 1
            }
            Some('`') if mdx => self.sample(at),
            _ => {
                let ends =
                    |letter| letter == '<' || (jsx && letter == '{') || (mdx && letter == '`');
                let long = rest.find(ends).unwrap_or(rest.len());
                self.push(Shape::Prose, at, at + long)
            }
        }
    }

    /// A code sample in backquotes, up to as many of them again.
    fn sample(&mut self, at: usize) -> usize {
        let rest = self.rest(at);
        let ticks = Self::run(rest, |letter| letter == '`');
        let (fence, inside) = rest.split_at(ticks);
        let long = inside.find(fence).map(|end| end + 2 * ticks);
        // A lone backquote is a letter; a fence goes on to the end.
        let end = at + long.unwrap_or(if ticks < 3 { ticks } else { rest.len() });
        self.quiet.push(at..end);
        end
    }
}
