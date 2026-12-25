//! How large a document is once its fragments are written out, counted
//! before anything walks it. A few hundred bytes of fragments that spread
//! one another twice are millions of fields, and the validation would visit
//! every one of them.

use std::collections::HashMap;

use async_graphql::parser::types::{Directive, ExecutableDocument, Selection, SelectionSet};
use async_graphql::{Name, Positioned, Variables};

use crate::argued::Argued;

/// What no document of ours comes near.
enum Most {
    /// Selections and spreads in one another: async-graphql's own limit,
    /// which it checks only after this.
    Nested = 32,
    /// Fragments. Each is checked on its own, spread or not.
    Fragments = 100,
    /// Bytes of an alias. It is written once for every item of a list.
    Alias = 64,
}

/// What a document, or a part of it, comes to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Size {
    /// The selections, spreads written out.
    pub(crate) fields: usize,
    /// The bytes of the arguments, each variable written out where it is
    /// used: that is how often the validation copies it.
    pub(crate) argued: usize,
    /// How often one of introspection's lists is opened inside another.
    /// Each time multiplies the answer by the length of the schema.
    pub(crate) lists: usize,
    /// Whether it asks for the schema.
    pub(crate) introspects: bool,
}

/// Counts a document, each fragment once.
struct Count<'doc> {
    document: &'doc ExecutableDocument,
    argued: Argued<'doc>,
    /// What each fragment comes to; `None` while it is being counted.
    fragments: HashMap<&'doc Name, Option<Size>>,
}

impl Size {
    /// Every operation and fragment of `document`. A fragment that spreads
    /// itself has no end, so it is as large as can be.
    pub(crate) fn of(document: &ExecutableDocument, variables: &Variables) -> Size {
        if document.fragments.len() > Most::Fragments as usize {
            return Size::endless();
        }
        let mut count = Count {
            document,
            argued: Argued::with(document, variables),
            fragments: HashMap::new(),
        };
        let written = document.fragments.keys();
        let fragments = written.fold(Size::default(), |most: Size, name| {
            let size = count.fragment(name, 0);
            Size {
                fields: most.fields.max(size.fields),
                ..most.with(size)
            }
        });
        let operations = document.operations.iter().map(|(_, operation)| {
            let own = count.directives(&operation.node.directives);
            own.with(count.set(&operation.node.selection_set.node, 0))
        });
        operations.fold(fragments, Size::with)
    }

    fn endless() -> Size {
        Size {
            fields: usize::MAX,
            ..Size::default()
        }
    }

    /// The two beside each other.
    fn with(self, other: Size) -> Size {
        Size {
            fields: self.fields.saturating_add(other.fields),
            argued: self.argued.saturating_add(other.argued),
            lists: self.lists.max(other.lists),
            introspects: self.introspects || other.introspects,
        }
    }

    /// The field `name` with this inside it.
    fn under(self, name: &str) -> Size {
        let list = matches!(
            name,
            "fields" | "inputFields" | "interfaces" | "possibleTypes"
        );
        Size {
            lists: self.lists + usize::from(list),
            introspects: self.introspects || matches!(name, "__schema" | "__type"),
            ..self
        }
    }
}

impl<'doc> Count<'doc> {
    fn set(&mut self, set: &'doc SelectionSet, depth: usize) -> Size {
        if depth > Most::Nested as usize {
            return Size::endless();
        }
        let items = set.items.iter();
        items.fold(Size::default(), |sum, item| {
            let one = Size {
                fields: 1,
                ..Size::default()
            };
            sum.with(one).with(self.selection(&item.node, depth + 1))
        })
    }

    fn selection(&mut self, selection: &'doc Selection, depth: usize) -> Size {
        match selection {
            Selection::Field(field) => {
                let field = &field.node;
                let alias = field.alias.as_ref().map_or(0, |alias| alias.node.len());
                if alias > Most::Alias as usize {
                    return Size::endless();
                }
                let told = Size {
                    argued: self.argued.field(field),
                    ..Size::default()
                };
                let own = told.with(self.directives(&field.directives));
                let inside = self.set(&field.selection_set.node, depth);
                own.with(inside.under(&field.name.node))
            }
            Selection::InlineFragment(inline) => {
                let own = self.directives(&inline.node.directives);
                own.with(self.set(&inline.node.selection_set.node, depth))
            }
            Selection::FragmentSpread(spread) => {
                let own = self.directives(&spread.node.directives);
                own.with(self.fragment(&spread.node.fragment_name.node, depth))
            }
        }
    }

    /// Directives count as fields do, and what they are told as arguments.
    fn directives(&self, directives: &'doc [Positioned<Directive>]) -> Size {
        let told = directives.iter().map(|directive| Size {
            fields: 1,
            argued: self.argued.directive(&directive.node),
            ..Size::default()
        });
        told.fold(Size::default(), Size::with)
    }

    fn fragment(&mut self, name: &'doc Name, depth: usize) -> Size {
        if let Some(counted) = self.fragments.get(name) {
            return counted.unwrap_or_else(Size::endless);
        }
        let Some(fragment) = self.document.fragments.get(name) else {
            return Size::default();
        };
        self.fragments.insert(name, None);
        let own = self.directives(&fragment.node.directives);
        let counted = own.with(self.set(&fragment.node.selection_set.node, depth));
        self.fragments.insert(name, Some(counted));
        counted
    }
}
