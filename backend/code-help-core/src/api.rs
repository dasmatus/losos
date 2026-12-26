//! What the box gives a widget's script and a mini-app: `api/*.json`. The
//! frames that give it are `admin-ui/app/public/widget-frame/` and
//! `admin-ui/app/src/app-frame/`.

use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde_json::{Map, Value};

use crate::kind::Kind;

mod parts;

/// Which frame a script runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Frame {
    Widget,
    App,
    /// Not a script: an expression of a widget made from a reading.
    Expression,
}

/// Something with a name: a member, a prop or a name every script has.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub(crate) struct Member {
    name: String,
    /// Its kind, as written.
    says: String,
    kind: Kind,
    /// The key of its description; the browser's own have none.
    about: Option<String>,
}

#[derive(Debug, losos_fields::Fields)]
#[fields(copy(frame))]
pub(crate) struct Api {
    frame: Frame,
    /// LosOS's own kinds by name, and the browser's.
    ours: Map<String, Value>,
    browser: Map<String, Value>,
}

impl Api {
    pub(crate) fn new(frame: Frame) -> Api {
        let mut ours = Self::read(match frame {
            Frame::Widget => include_str!("../api/widget.json"),
            Frame::App => include_str!("../api/app.json"),
            Frame::Expression => include_str!("../api/expression.json"),
        });
        ours.extend(Self::read(include_str!("../api/shared.json")));
        Api {
            frame,
            ours,
            browser: match frame {
                Frame::Expression => Map::new(),
                _ => Self::read(include_str!("../api/browser.json")),
            },
        }
    }

    fn read(json: &str) -> Map<String, Value> {
        serde_json::from_str(json).unwrap_or_default()
    }

    /// The members written under a kind's name, and whether they are ours.
    fn written(&self, name: &str) -> Option<(&Map<String, Value>, bool)> {
        let ours = self.ours.get(name).and_then(Value::as_object);
        let browser = || self.browser.get(name).and_then(Value::as_object);
        ours.map(|members| (members, true))
            .or_else(|| Some((browser()?, false)))
    }

    /// Whether LosOS lists every member of a kind of this name.
    pub(crate) fn lists(&self, name: &str) -> bool {
        self.ours.get(name).is_some_and(Value::is_object)
    }

    /// The members of a value: those of its kind, by its item for a list.
    pub(crate) fn members(&self, kind: &Kind) -> Vec<Member> {
        let (name, item) = match kind {
            Kind::List(item) | Kind::Promise(item) => {
                let list = matches!(kind, Kind::List(_));
                (if list { "Array" } else { "Promise" }, Some(item))
            }
            Kind::Number => ("Number", None),
            Kind::Named(name) if self.choices(kind).is_none() => (name.as_str(), None),
            Kind::Named(_) | Kind::Text | Kind::Choice(_) => ("String", None),
            Kind::Object(fields) => return fields.iter().map(Member::own).collect(),
            _ => return Vec::new(),
        };
        let Some((members, ours)) = self.written(name) else {
            return Vec::new();
        };
        let known = |kind: &Kind| match (kind, item) {
            (Kind::Named(name), Some(item)) if name == "Item" => Some(Kind::clone(item)),
            _ => None,
        };
        let read = members.iter().map(|(member, says)| {
            let says = says.as_str().unwrap_or("any");
            Member::build()
                .name(member.clone())
                .kind(Kind::read(says).with(&known))
                .says(says.replace("Item", &item.map_or_default(|item| item.says())))
                .about(ours.then(|| format!("codeHelp.{name}.{member}")))
                .done()
        });
        read.collect()
    }

    pub(crate) fn member(&self, kind: &Kind, name: &str) -> Option<Member> {
        let mut members = self.members(kind).into_iter();
        members.find(|member| member.name == name)
    }

    /// The names every script has, LosOS's first.
    pub(crate) fn globals(&self) -> Vec<Member> {
        let of = |kinds: &Map<String, Value>, ours: bool| -> Vec<Member> {
            let globals = kinds.get("globals").and_then(Value::as_object);
            let globals = globals.into_iter().flatten();
            globals
                .map(|(name, says)| {
                    let says = says.as_str().unwrap_or("any");
                    let about = ours.then(|| format!("codeHelp.{name}"));
                    Member::read(name, says, about)
                })
                .collect()
        };
        let mut globals = of(&self.ours, true);
        globals.extend(of(&self.browser, false));
        globals
    }

    /// The texts a kind allows.
    pub(crate) fn choices(&self, kind: &Kind) -> Option<Vec<String>> {
        match kind {
            Kind::Choice(texts) => Some(texts.clone()),
            Kind::Named(name) => {
                let texts = self.ours.get(&format!("{name}:choices"))?.as_array()?;
                let texts = texts.iter().filter_map(Value::as_str);
                Some(texts.map(ToString::to_string).collect())
            }
            _ => None,
        }
    }

    /// What a new object of a class is.
    pub(crate) fn made(class: &str) -> Kind {
        match class {
            "Date" => Kind::Named("DateValue".to_string()),
            "Array" => Kind::List(Box::new(Kind::Any)),
            _ => Kind::Any,
        }
    }
}

impl Member {
    pub(crate) fn read(name: &str, says: &str, about: Option<String>) -> Member {
        Member {
            name: name.to_string(),
            says: says.to_string(),
            kind: Kind::read(says),
            about,
        }
    }

    fn own((name, kind): &(String, Kind)) -> Member {
        Member {
            name: name.clone(),
            says: kind.says(),
            kind: kind.clone(),
            about: None,
        }
    }

    /// As documentation writes it: `metric(name: Reading) => …`, `lang: Language`.
    pub(crate) fn shape(&self) -> String {
        let says = self.says.replace('@', "");
        match self.kind {
            Kind::Function(_) => format!("{}{says}", self.name),
            _ => format!("{}: {says}", self.name),
        }
    }
}
