//! The names an app may use, and what to say of the ones that do not work.

use alloc::string::String;

use super::browser::Browser;

/// A list of names the frame knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Names {
    /// React's hooks and helpers, bound before the app's code.
    Hooks,
    /// The LosOS components (`admin-ui/app/src/app-frame/ui.tsx`).
    Components,
    /// The data hooks and the box (`admin-ui/app/src/app-frame/data.ts`).
    Data,
    /// What a browser gives every script. A name outside this list, the
    /// three above and the app's own is a mistake.
    Browser,
    /// What a list has and a collection does not: `useCollection` gives an
    /// object with `items` and the writes, and a small model often sorts or
    /// maps the object itself, which stops the app as it starts.
    List,
    /// The members of the frame's `losos` object.
    Losos,
}

impl Names {
    #[must_use]
    pub fn all(self) -> &'static [&'static str] {
        match self {
            Names::Hooks => &[
                "useState",
                "useEffect",
                "useMemo",
                "useRef",
                "useCallback",
                "useReducer",
                "useLayoutEffect",
                "Fragment",
            ],
            Names::Components => &[
                "Page", "Card", "Stack", "Row", "Text", "Heading", "Button", "Input", "TextArea",
                "Select", "Checkbox", "Badge", "Progress", "Stat", "Table", "Empty",
            ],
            Names::Data => &["useCollection", "useStored", "losos"],
            Names::Browser => Browser::names(),
            Names::List => &[
                "map", "filter", "sort", "find", "reduce", "forEach", "length", "slice", "some",
                "every", "includes",
            ],
            Names::Losos => &["metric", "lang", "user"],
        }
    }

    #[must_use]
    pub fn has(self, name: &str) -> bool {
        self.all().contains(&name)
    }

    /// Whether every app has `name` without making it.
    #[must_use]
    pub fn bound(name: &str) -> bool {
        [Names::Hooks, Names::Components, Names::Data, Names::Browser]
            .iter()
            .any(|list| list.has(name))
    }

    /// What to use in place of a name that does not work inside the frame;
    /// `None` for any other name.
    pub(super) fn instead_of(name: &str) -> Option<&'static str> {
        Some(match name {
            "localStorage" | "sessionStorage" | "indexedDB" => {
                "keep data with useCollection or useStored instead"
            }
            "alert" => "show the message in the page, for example in a <Text>",
            "confirm" => "show a second button that confirms instead",
            "prompt" => "use an <Input> in the page instead",
            _ => return None,
        })
    }

    /// Packages an import may name without it being a mistake: React itself
    /// and LosOS. Their names are in scope anyway, so the import is dropped.
    #[must_use]
    pub fn is_known_package(source: &str) -> bool {
        matches!(source, "react" | "react-dom" | "react-dom/client" | "losos")
            || source.starts_with("@losos/")
            || source.starts_with("losos/")
    }

    #[must_use]
    pub fn is_component(name: &str) -> bool {
        name.starts_with(|first: char| first.is_ascii_uppercase())
    }

    /// The component the frame mounts, out of the names `declared` at the
    /// top: `App`, or else the last component. A model that names it after
    /// the app (`TodoApp`) is understood.
    #[must_use]
    pub fn entry(declared: &[String]) -> Option<&str> {
        let mut components = declared
            .iter()
            .map(String::as_str)
            .filter(|name| Names::is_component(name));
        if declared.iter().any(|name| name == "App") {
            Some("App")
        } else {
            components.next_back()
        }
    }
}
