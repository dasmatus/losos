//! Rule 10: a struct keeps its fields to itself. Any `pub` counts,
//! `pub(crate)` and `pub(super)` too, on named and tuple fields alike. An
//! enum's variants have no visibility of their own and are left alone.

use syn::visit::{self, Visit};

use crate::attrs::Attributes;
use crate::rule::{Finding, Rule};

/// Walks one parsed file and notes every field open to other code.
pub(crate) struct OpenFieldCheck {
    findings: Vec<Finding>,
}

impl OpenFieldCheck {
    /// Checks `file`; test code may keep its structs open.
    pub(crate) fn check(file: &syn::File, in_tests: bool) -> Vec<Finding> {
        let mut check = OpenFieldCheck {
            findings: Vec::new(),
        };
        if !in_tests {
            check.visit_file(file);
        }
        check.findings
    }

    fn note(&mut self, owner: &syn::Ident, index: usize, field: &syn::Field) {
        if matches!(field.vis, syn::Visibility::Inherited) {
            return;
        }
        let name = field
            .ident
            .as_ref()
            .map_or_else(|| index.to_string(), ToString::to_string);
        let what = format!("field `{owner}.{name}` is open");
        self.findings.push(Finding::new(Rule::OpenField, what));
    }
}

impl<'ast> Visit<'ast> for OpenFieldCheck {
    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if !Attributes::new(&node.attrs).is_cfg_test() {
            visit::visit_item_mod(self, node);
        }
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if !Attributes::new(&node.attrs).is_test_function() {
            visit::visit_item_fn(self, node);
        }
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        if Attributes::new(&node.attrs).is_cfg_test() {
            return;
        }
        for (index, field) in node.fields.iter().enumerate() {
            self.note(&node.ident, index, field);
        }
    }
}
