//! Where the code of a Markdown text is: its fenced blocks, its indented
//! lines and its properties.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::ops::Range;

/// A fenced block. Places are bytes.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Block {
    /// The language its first line names, in small letters.
    language: String,
    /// Where that name stands, or could.
    name: Range<usize>,
    code: Range<usize>,
    closed: bool,
    /// Whether every line starts with a `>`, which is not code.
    quoted: bool,
}

/// The fence a block began with.
#[derive(Debug, Clone, Copy)]
struct Fence {
    mark: char,
    long: usize,
}

#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get(blocks))]
pub(crate) struct Markdown {
    blocks: Vec<Block>,
    /// The properties at the start, and lines that are code by their indent.
    quiet: Vec<Range<usize>>,
    fence: Option<Fence>,
    in_list: bool,
    in_text: bool,
}

impl Markdown {
    pub(crate) fn of(text: &str) -> Markdown {
        let mut markdown = Markdown::default();
        let mut at = Markdown::properties(text);
        markdown.quiet.push(0..at);
        for line in text[at..].split_inclusive('\n') {
            markdown.line(line, at);
            at += line.len();
        }
        if markdown.fence.is_some() {
            if let Some(block) = markdown.blocks.last_mut() {
                block.code.end = text.len();
            }
        }
        markdown
    }

    /// The bytes of the properties, with the lines around them.
    fn properties(text: &str) -> usize {
        let mut lines = text.split_inclusive('\n');
        let Some(first) = lines.next().filter(|line| line.trim_end() == "---") else {
            return 0;
        };
        let mut at = first.len();
        for line in lines {
            at += line.len();
            if matches!(line.trim_end(), "---" | "...") {
                return at;
            }
        }
        0
    }

    fn line(&mut self, line: &str, at: usize) {
        let bare = line.trim_start_matches([' ', '\t', '>']);
        let lead = &line[..line.len() - bare.len()];
        let bare = bare.trim_end();
        let mark = bare.chars().next().unwrap_or(' ');
        let long = bare.chars().take_while(|letter| *letter == mark).count();
        if let Some(fence) = self.fence {
            if mark == fence.mark && long >= fence.long && bare.len() == long {
                self.fence = None;
                if let Some(block) = self.blocks.last_mut() {
                    block.closed = true;
                    block.code.end = at;
                }
            }
            return;
        }
        let info = &bare[bare.len().min(long * mark.len_utf8())..];
        if matches!(mark, '`' | '~') && long >= 3 && !info.contains('`') {
            self.fence = Some(Fence { mark, long });
            let word = info.trim_start();
            let name = word.split([' ', '\t', ',', '{', ':']).next();
            let name = name.unwrap_or_default();
            let from = at + lead.len() + bare.len() - word.len();
            let code = at + line.len();
            self.blocks.push(Block {
                language: name.to_lowercase(),
                name: from..from + name.len(),
                code: code..code,
                closed: false,
                quoted: lead.contains('>'),
            });
            self.in_text = false;
            return;
        }
        self.outside(bare, lead, at..at + line.len());
    }

    /// A line outside every fence. Four spaces make it code where neither a
    /// list nor a paragraph goes on.
    fn outside(&mut self, bare: &str, lead: &str, line: Range<usize>) {
        if bare.is_empty() {
            self.in_text = false;
            return;
        }
        let deep = lead.contains('\t') || lead.len() >= 4;
        let item = Markdown::is_item(bare);
        if deep && !self.in_list && !self.in_text && !lead.contains('>') {
            self.quiet.push(line);
            return;
        }
        if item {
            self.in_list = true;
        } else if lead.is_empty() && !self.in_text {
            self.in_list = false;
        }
        self.in_text = !bare.starts_with('#');
    }

    fn is_item(bare: &str) -> bool {
        let number = bare.trim_start_matches(|letter: char| letter.is_ascii_digit());
        let rest = if number.len() < bare.len() {
            number.strip_prefix(['.', ')'])
        } else {
            bare.strip_prefix(['-', '*', '+'])
        };
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
    }

    /// Whether a byte is in what people read, and not in code or properties.
    pub(crate) fn is_prose(&self, text: &str, at: usize) -> bool {
        let line = text[..at].rfind('\n').map_or(0, |end| end + 1);
        let in_block = self.blocks.iter().any(|block| {
            let fenced = block.name.start <= at || line == Markdown::line_of(text, block);
            fenced && (at < block.code.end || !block.closed || line == block.code.end)
        });
        let quiet = self.quiet.iter().any(|range| range.contains(&line));
        !in_block && !quiet && !Markdown::in_span(&text[line..at])
    }

    /// Where the line a block's fence stands on starts.
    fn line_of(text: &str, block: &Block) -> usize {
        text[..block.name.start]
            .rfind('\n')
            .map_or(0, |end| end + 1)
    }

    /// Whether a line, as far as it goes, ends inside `code`.
    fn in_span(before: &str) -> bool {
        let mut rest = before;
        while let Some(open) = rest.find('`') {
            let long = rest[open..].len() - rest[open..].trim_start_matches('`').len();
            let ticks = &rest[open..open + long];
            let inside = &rest[open + long..];
            let Some(end) = inside.find(ticks) else {
                return true;
            };
            rest = &inside[end + long..];
        }
        false
    }

    /// The headings, each with the `#`s it is written with.
    pub(crate) fn headings(text: &str) -> Vec<String> {
        let markdown = Markdown::of(text);
        let mut at = 0;
        let mut headings = Vec::new();
        for line in text.split_inclusive('\n') {
            let bare = line.trim();
            let level = bare.len() - bare.trim_start_matches('#').len();
            let named = (1..=6).contains(&level) && bare[level..].starts_with([' ', '\t']);
            if named && markdown.is_prose(text, at) {
                headings.push(bare.to_string());
            }
            at += line.len();
        }
        headings
    }
}
