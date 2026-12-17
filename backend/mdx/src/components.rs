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
    /// An element with no props.
    const fn plain(name: &'static str) -> Component {
        Component {
            name,
            props: &[],
            required: &[],
        }
    }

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
    Component::plain("Columns"),
    Component::plain("Column"),
    Component::plain("Tabs"),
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
    Component::plain("Notes"),
    Component::plain("PageBreak"),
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
    Component::plain("Header"),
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
    Component::plain("Footer"),
    Component::plain("PageNumber"),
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
    Component {
        name: "Issue",
        props: &[("id", Prop::Text)],
        required: &["id"],
    },
    Component {
        name: "Board",
        props: &[
            ("project", Prop::Text),
            ("state", Prop::Text),
            ("assignee", Prop::Text),
            ("label", Prop::Text),
            ("q", Prop::Text),
            ("layout", Prop::Choice(&["list", "board"])),
            ("title", Prop::Text),
            ("limit", Prop::Number),
        ],
        required: &[],
    },
    Component {
        name: "Issue",
        props: &[("id", Prop::Text)],
        required: &["id"],
    },
    Component {
        name: "Board",
        props: &[
            ("project", Prop::Text),
            ("state", Prop::Text),
            ("assignee", Prop::Text),
            ("label", Prop::Text),
            ("q", Prop::Text),
            ("layout", Prop::Choice(&["list", "board"])),
            ("title", Prop::Text),
            ("limit", Prop::Number),
        ],
        required: &[],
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
    Component::plain("br"),
    Component::plain("kbd"),
    Component::plain("mark"),
    Component::plain("s"),
    Component::plain("small"),
    Component::plain("sub"),
    Component::plain("sup"),
    Component::plain("u"),
];

/// The element a JSX name stands for, if a document may use it.
pub(crate) fn find(name: &str) -> Option<&'static Component> {
    COMPONENTS.iter().chain(INTRINSIC).find(|c| c.name == name)
}
