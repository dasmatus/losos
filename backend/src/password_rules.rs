//! The rules an administrator adds for passwords on this box. They live in
//! `documents-core`, without std; lososd hands them the clock and the name.

pub use losos_documents_core::password_rules::{Check, Class, PasswordRules, Rule, Setting};
