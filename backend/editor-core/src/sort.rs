//! What a suggestion is, which picks its icon.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Keyword,
    /// A name the box gives, such as `password`.
    Given,
    /// A name the text gives itself.
    Own,
    Method,
    Function,
    Property,
    /// A component or a class.
    Class,
    /// One of the values something takes.
    Value,
    Colour,
    File,
    /// A page or note a link leads to.
    Page,
    Heading,
    Tag,
}

impl Sort {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Sort::Keyword => "keyword",
            Sort::Given => "constant",
            Sort::Own => "variable",
            Sort::Method => "method",
            Sort::Function => "function",
            Sort::Property => "property",
            Sort::Class => "class",
            Sort::Value => "value",
            Sort::Colour => "colour",
            Sort::File => "file",
            Sort::Page => "page",
            Sort::Heading => "heading",
            Sort::Tag => "tag",
        }
    }

    /// The Language Server Protocol's number for it.
    #[must_use]
    pub fn number(self) -> u8 {
        match self {
            Sort::Method => 2,
            Sort::Function => 3,
            Sort::Own => 6,
            Sort::Class => 7,
            Sort::Property => 10,
            Sort::Value => 12,
            Sort::Keyword | Sort::Tag => 14,
            Sort::Colour => 16,
            Sort::File => 17,
            Sort::Page | Sort::Heading => 18,
            Sort::Given => 21,
        }
    }
}
