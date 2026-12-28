//! Rule 9: tests live in their own files. A source file may declare a test
//! module (`#[cfg(test)] mod tests;`) and hold nothing else that is
//! compiled for tests only.

use syn::visit::{self, Visit};
use syn::{ImplItem, Item};

use crate::attrs::Attributes;
use crate::rule::{Finding, Rule};

/// Walks one parsed file and notes the test code it holds.
pub(crate) struct InlineTestCheck {
    findings: Vec<Finding>,
}

impl InlineTestCheck {
    /// Checks `file`; a file that is test code as a whole holds no other.
    pub(crate) fn check(file: &syn::File, in_tests: bool) -> Vec<Finding> {
        let mut check = InlineTestCheck {
            findings: Vec::new(),
        };
        if !in_tests {
            check.visit_file(file);
        }
        check.findings
    }

    fn note(&mut self, what: String) {
        self.findings.push(Finding::new(Rule::InlineTest, what));
    }

    /// What of `item` is test code, unless it only declares a test file or
    /// brings std into a `no_std` crate's tests.
    fn test_part(item: &Item) -> Option<String> {
        let (attrs, what) = match item {
            Item::Mod(node) if node.content.is_some() => {
                (&node.attrs, format!("test module `{}`", node.ident))
            }
            Item::Fn(node) => (&node.attrs, format!("test code `fn {}`", node.sig.ident)),
            Item::Struct(node) => (&node.attrs, format!("test code `struct {}`", node.ident)),
            Item::Enum(node) => (&node.attrs, format!("test code `enum {}`", node.ident)),
            Item::Trait(node) => (&node.attrs, format!("test code `trait {}`", node.ident)),
            Item::Type(node) => (&node.attrs, format!("test code `type {}`", node.ident)),
            Item::Const(node) => (&node.attrs, format!("test code `const {}`", node.ident)),
            Item::Static(node) => (&node.attrs, format!("test code `static {}`", node.ident)),
            Item::Impl(node) => (&node.attrs, "a test-only impl".to_owned()),
            Item::Use(node) => (&node.attrs, "a test-only use".to_owned()),
            Item::Macro(node) => (&node.attrs, "a test-only macro".to_owned()),
            _ => return None,
        };
        Self::is_test(attrs).then_some(what)
    }

    fn is_test(attrs: &[syn::Attribute]) -> bool {
        let attrs = Attributes::new(attrs);
        attrs.is_cfg_test() || attrs.is_test_function()
    }
}

impl<'ast> Visit<'ast> for InlineTestCheck {
    fn visit_item(&mut self, node: &'ast Item) {
        match Self::test_part(node) {
            Some(what) => self.note(what),
            None => visit::visit_item(self, node),
        }
    }

    fn visit_impl_item(&mut self, node: &'ast ImplItem) {
        if let ImplItem::Fn(method) = node {
            if Self::is_test(&method.attrs) {
                self.note(format!("test code `fn {}`", method.sig.ident));
            }
        }
        visit::visit_impl_item(self, node);
    }
}
