//! Rhai as password rules use it: `rule "…" { … }`, the words this language
//! adds, and nothing that reaches outside a script or leaves it early.

use alloc::{
    boxed::Box,
    format,
    rc::Rc,
    string::{String, ToString},
    vec::Vec,
};
use core::cell::RefCell;

use losos_people_core::password::Secret;
use rhai::packages::{
    BasicArrayPackage, BasicMapPackage, BasicMathPackage, CorePackage, LogicPackage,
    MoreStringPackage, Package,
};
use rhai::{Array, Dynamic, Engine, EvalAltResult, EvalContext, Expression, INT};

use crate::flaw::Note;
use crate::limits::Limit;
use crate::patterns::Patterns;
use crate::program::Outcome;
use crate::words::Words;

/// What a run leaves behind: each rule it came to.
pub(crate) type Board = Rc<RefCell<Vec<Outcome>>>;

/// Makes the engine a script is read and run with.
pub(crate) struct Language;

impl Language {
    pub(crate) fn engine(board: &Board) -> Result<Engine, String> {
        let mut engine = Engine::new_raw();
        for package in [
            CorePackage::new().as_shared_module(),
            LogicPackage::new().as_shared_module(),
            BasicMathPackage::new().as_shared_module(),
            BasicArrayPackage::new().as_shared_module(),
            BasicMapPackage::new().as_shared_module(),
            MoreStringPackage::new().as_shared_module(),
        ] {
            engine.register_global_module(package);
        }
        // A rule that ended the whole script would hide the rules after it.
        for word in [
            "return", "exit", "throw", "try", "eval", "Fn", "call", "curry",
        ] {
            engine.disable_symbol(word);
        }
        engine
            .register_fn("exit", || Note::stop::<()>("a script cannot end early"))
            .register_fn("exit", |_: Dynamic| {
                Note::stop::<()>("a script cannot end early")
            });
        engine.set_strict_variables(true);
        Self::bound(&mut engine);
        Self::count(&mut engine);
        Self::search(&mut engine);
        Self::rules(&mut engine, board)?;
        Ok(engine)
    }

    fn bound(engine: &mut Engine) {
        engine
            .set_max_operations(Limit::Steps as u64)
            .set_max_expr_depths(Limit::Depth.size())
            .set_max_variables(Limit::Names.size())
            .set_max_string_size(Limit::TextBytes.size())
            .set_max_array_size(Limit::Entries.size())
            .set_max_map_size(Limit::Entries.size());
    }

    /// How many characters of a kind, sorted as [`Secret::chosen`] does.
    fn count(engine: &mut Engine) {
        for (name, holds) in [
            ("lowercase", char::is_lowercase as fn(char) -> bool),
            ("uppercase", char::is_uppercase),
            ("digits", char::is_numeric),
            ("symbols", Secret::is_symbol),
        ] {
            engine.register_fn(name, move |text: &str| {
                let found = text.chars().filter(|letter| holds(*letter)).count();
                INT::try_from(found).unwrap_or(INT::MAX)
            });
        }
    }

    fn search(engine: &mut Engine) {
        engine
            .register_fn("times", Words::times)
            .register_fn("times", |text: &str, words: Array| {
                Words::times_any(text, &words)
            })
            .register_fn("has", |text: &str, word: &str| Words::times(text, word) > 0)
            .register_fn("has", |text: &str, number: INT| {
                text.contains(&number.to_string())
            })
            .register_fn("has", |text: &str, words: Array| {
                Words::times_any(text, &words) > 0
            });
        let patterns = Rc::new(RefCell::new(Patterns::default()));
        let shared = Rc::clone(&patterns);
        engine
            .register_fn("matches", move |text: &str, pattern: &str| {
                shared.borrow_mut().matches(text, pattern)
            })
            .register_fn("find_all", move |text: &str, pattern: &str| {
                patterns.borrow_mut().find_all(text, pattern)
            });
    }

    fn rules(engine: &mut Engine, board: &Board) -> Result<(), String> {
        let board = Rc::clone(board);
        engine
            .register_custom_syntax(
                ["rule", "$string$", "$block$"],
                false,
                move |context, parts| Self::rule(&board, context, parts),
            )
            .map(|_| ())
            .map_err(|why| format!("the rule language does not start: {why}"))
    }

    /// One `rule` as it runs: its answer goes on the board.
    fn rule(
        board: &Board,
        context: &mut EvalContext,
        parts: &[Expression],
    ) -> Result<Dynamic, Box<EvalAltResult>> {
        let [sentence, body] = parts else {
            return Note::stop("a rule is a sentence and a block");
        };
        let says = sentence.get_string_value().unwrap_or_default().trim();
        let place = sentence.position();
        let most = Limit::SentenceChars.size();
        if says.is_empty() || says.chars().count() > most || says.chars().any(char::is_control) {
            let why = format!("a rule's sentence is one line of 1 to {most} characters");
            return Note::stop_at(why, place);
        }
        let kept = context.eval_expression_tree(body)?.as_bool().or_else(|_| {
            let why = format!("the rule \"{says}\" has to end in something true or false");
            Note::stop_at(why, place)
        })?;
        let mut board = board.borrow_mut();
        if board.len() >= Limit::Rules.size() {
            let why = format!("at most {} rules", Limit::Rules.size());
            return Note::stop_at(why, place);
        }
        board.push(Outcome::new(says, kept));
        Ok(Dynamic::UNIT)
    }
}
