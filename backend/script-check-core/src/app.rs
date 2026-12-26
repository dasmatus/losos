//! The whole check of an app.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_documents_core::app_source::{Names, Problem, SourceText};
use oxc::allocator::Allocator;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::{SourceType, Span};

use crate::collections::Collections;
use crate::early::Early;
use crate::modules::Stripped;
use crate::names::AppNames;
use crate::{Found, Syntax};

/// An app's source, checked.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct AppCheck {
    /// The source without its imports and exports, when it parses.
    script: Option<String>,
    /// The component to mount.
    entry: Option<String>,
    found: Vec<Found>,
}

impl AppCheck {
    #[must_use]
    pub fn of(source: &str) -> AppCheck {
        if source.trim().is_empty() {
            return Self::stopped(vec![Found::new(Span::new(0, 0), &Problem::Empty)]);
        }
        // Syntax first: nothing else can be said about code that does not parse.
        let broken = Syntax::Jsx.check(source);
        if !broken.is_empty() {
            return Self::stopped(broken);
        }
        let Some((script, mut found)) = Stripped::of(source) else {
            return Self::stopped(vec![Found::new(Span::new(0, 0), &Problem::NotJsx)]);
        };
        let text = SourceText::new(&script);
        let allocator = Allocator::default();
        let parsed = Parser::new(&allocator, &script, SourceType::jsx()).parse();
        let declared = AppNames::top_level(&parsed.program);
        let entry = Names::entry(&declared).map(ToString::to_string);
        if entry.is_none() {
            found.push(Found::new(Span::new(0, 0), &Problem::NoEntry));
        }
        let built = SemanticBuilder::new().with_build_nodes(true);
        let semantic = built.build(&parsed.program).semantic;
        found.extend(Early::uses(&semantic, text));
        found.extend(Collections::used_as_lists(&semantic, text));
        found.extend(AppNames::unknown(&semantic, text));
        found.extend(AppNames::members(&semantic, text));
        AppCheck {
            script: Some(script),
            entry,
            found,
        }
    }

    /// A check that ended early, with nothing to run.
    fn stopped(found: Vec<Found>) -> AppCheck {
        AppCheck {
            script: None,
            entry: None,
            found,
        }
    }
}
