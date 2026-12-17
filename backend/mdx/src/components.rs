//! The elements a document may use: LosOS's components and a few plain
//! HTML ones. Anything else is refused. A component is markup, never code:
//! its props are strings checked here, and the HTML each one becomes is
//! written by `render`, not by the document.

mod prop;
pub use prop::Prop;

/// One element a document may write.
#[derive(Debug)]
pub struct Component {
    pub name: &'static str,
    pub props: &'static [(&'static str, Prop)],
    /// Props without which the element is drawn as its children alone.
    pub required: &'static [&'static str],
}

impl Component {
    #[must_use]
    pub fn prop(&self, name: &str) -> Option<Prop> {
        self.props.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
    }
}

const CALLOUT_TYPES: &[&str] = &["note", "tip", "important", "warning", "caution"];
const SLIDE_LAYOUTS: &[&str] = &["title", "content", "two-columns", "picture"];
const CHART_TYPES: &[&str] = &["bar", "line", "area", "pie", "donut"];
const ALIGN: &[&str] = &["left", "center", "right"];
const DATE_FORMATS: &[&str] = &["short", "long"];
const BUTTON_VARIANTS: &[&str] = &["primary", "secondary", "outline", "ghost", "link"];
const BUTTON_SIZES: &[&str] = &["sm", "md", "lg"];

/// LosOS's components, in README.md's order.
pub const COMPONENTS: &[Component] = &[
    Component {
        name: "Callout",
        props: &[("type", Prop::Choice(CALLOUT_TYPES)), ("title", Prop::Text)],
        required: &[],
    },
    Component {
        name: "Details",
        props: &[("summary", Prop::Text), ("open", Prop::Flag)],
        required: &[],
    },
    Component {
        name: "Columns",
        props: &[],
        required: &[],
    },
    Component {
        name: "Column",
        props: &[],
        required: &[],
    },
    Component {
        name: "Tabs",
        props: &[],
        required: &[],
    },
    Component {
        name: "Tab",
        props: &[("label", Prop::Text)],
        required: &["label"],
    },
    Component {
        name: "Figure",
        props: &[
            ("src", Prop::File),
            ("alt", Prop::Text),
            ("caption", Prop::Text),
            ("id", Prop::Text),
            ("kind", Prop::Choice(&["figure", "table", "listing"])),
        ],
        required: &[],
    },
    Component {
        name: "Embed",
        props: &[("href", Prop::Url), ("title", Prop::Text)],
        required: &["href"],
    },
    Component {
        name: "Button",
        props: &[
            ("href", Prop::Url),
            ("variant", Prop::Choice(BUTTON_VARIANTS)),
            ("size", Prop::Choice(BUTTON_SIZES)),
        ],
        required: &["href"],
    },
    Component {
        name: "Slide",
        props: &[("layout", Prop::Choice(SLIDE_LAYOUTS))],
        required: &[],
    },
    Component {
        name: "Notes",
        props: &[],
        required: &[],
    },
    Component {
        name: "PageBreak",
        props: &[],
        required: &[],
    },
    Component {
        name: "TableOfContents",
        props: &[("title", Prop::Text)],
        required: &[],
    },
    Component {
        name: "ListOfFigures",
        props: &[
            ("kind", Prop::Choice(&["figure", "table", "listing"])),
            ("title", Prop::Text),
        ],
        required: &[],
    },
    Component {
        name: "Ref",
        props: &[("to", Prop::Text)],
        required: &["to"],
    },
    Component {
        name: "Header",
        props: &[],
        required: &[],
    },
    Component {
        name: "LetterPart",
        props: &[(
            "part",
            Prop::Choice(&[
                "return",
                "address",
                "info",
                "reference",
                "date",
                "head",
                "signature",
            ]),
        )],
        required: &["part"],
    },
    Component {
        name: "Footer",
        props: &[],
        required: &[],
    },
    Component {
        name: "PageNumber",
        props: &[],
        required: &[],
    },
    Component {
        name: "Table",
        props: &[("caption", Prop::Text), ("id", Prop::Text)],
        required: &[],
    },
    Component {
        name: "Row",
        props: &[("header", Prop::Flag)],
        required: &[],
    },
    Component {
        name: "Cell",
        props: &[
            ("colSpan", Prop::Number),
            ("rowSpan", Prop::Number),
            ("align", Prop::Choice(ALIGN)),
        ],
        required: &[],
    },
    Component {
        name: "Comment",
        props: &[
            ("id", Prop::Text),
            ("author", Prop::Text),
            ("date", Prop::Date),
            ("text", Prop::Text),
        ],
        required: &["text"],
    },
    Component {
        name: "Equation",
        props: &[("tex", Prop::Text), ("inline", Prop::Flag)],
        required: &["tex"],
    },
    Component {
        name: "Chart",
        props: &[
            ("src", Prop::File),
            ("range", Prop::Text),
            ("data", Prop::Text),
            ("series", Prop::Text),
            ("type", Prop::Choice(CHART_TYPES)),
            ("title", Prop::Text),
            ("id", Prop::Text),
        ],
        required: &[],
    },
    Component {
        name: "Mention",
        props: &[("login", Prop::Text)],
        required: &["login"],
    },
    Component {
        name: "Date",
        props: &[
            ("value", Prop::Date),
            ("format", Prop::Choice(DATE_FORMATS)),
        ],
        required: &["value"],
    },
];

/// Plain HTML elements a document may write in MDX, as themselves. Only
/// `abbr` takes an attribute.
pub const INTRINSIC: &[Component] = &[
    Component {
        name: "abbr",
        props: &[("title", Prop::Text)],
        required: &[],
    },
    Component {
        name: "br",
        props: &[],
        required: &[],
    },
    Component {
        name: "kbd",
        props: &[],
        required: &[],
    },
    Component {
        name: "mark",
        props: &[],
        required: &[],
    },
    Component {
        name: "s",
        props: &[],
        required: &[],
    },
    Component {
        name: "small",
        props: &[],
        required: &[],
    },
    Component {
        name: "sub",
        props: &[],
        required: &[],
    },
    Component {
        name: "sup",
        props: &[],
        required: &[],
    },
    Component {
        name: "u",
        props: &[],
        required: &[],
    },
];

/// The element a JSX name stands for, if a document may use it.
pub(crate) fn find(name: &str) -> Option<&'static Component> {
    COMPONENTS.iter().chain(INTRINSIC).find(|c| c.name == name)
}
