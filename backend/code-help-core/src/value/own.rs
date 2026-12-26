//! What the names a script gives itself stand for.

use super::Script;
use crate::kind::Kind;
use crate::names::{Own, Source, Step};

impl<'a> Script<'a> {
    pub(super) fn name(&self, name: &str, index: usize, depth: usize) -> Kind {
        if let Some(own) = self.names.find(name, index) {
            return self.own(own, depth);
        }
        let mut globals = self.api.globals().into_iter();
        let global = globals.find(|global| global.name() == name);
        global.map_or(Kind::Any, |global| global.kind().clone())
    }

    /// What a name of the script holds.
    pub(crate) fn own(&self, own: &Own<'a>, depth: usize) -> Kind {
        let whole = match own.source() {
            Source::Value(from) => self.value(*from, usize::MAX, depth + 1).0,
            Source::Argument { function, place } => self.passed(*function, *place, depth + 1),
            Source::Function | Source::Unknown => Kind::Any,
        };
        own.path()
            .iter()
            .fold(whole, |kind, step| match (step, kind) {
                (Step::Member(name), kind) => self.member(&kind, name),
                (Step::Place(place), Kind::Pair(kinds)) => {
                    kinds.into_iter().nth(*place).unwrap_or(Kind::Any)
                }
                (Step::Each | Step::Place(_), Kind::List(item)) => *item,
                _ => Kind::Any,
            })
    }

    /// What a function written as an argument, or as a prop, is given.
    fn passed(&self, function: usize, place: usize, depth: usize) -> Kind {
        if depth >= 24 {
            return Kind::Any;
        }
        let wanted = self.wanted(function);
        let Kind::Function(signature) = wanted else {
            return Kind::Any;
        };
        let takes = signature.takes().get(place);
        takes.map_or(Kind::Any, |takes| takes.kind().clone())
    }
}
