//! Rules 1, 2, 4, 5, 7 and 8's `extern crate std`, over one file's syntax tree.

use syn::visit::{self, Visit};

use crate::attrs::{Attributes, Silencer};
use crate::names::ShortNames;
use crate::no_std::NoStdCheck;
use crate::rule::{Finding, Rule};

/// Walks one parsed file and notes every rule it breaks.
pub(crate) struct SyntaxCheck {
    pub(crate) findings: Vec<Finding>,
    test_depth: usize,
}

impl SyntaxCheck {
    /// Checks `text`; `in_tests` says the whole file is test code.
    pub(crate) fn check(text: &str, in_tests: bool) -> Result<Vec<Finding>, syn::Error> {
        let file = syn::parse_file(text)?;
        let mut check = SyntaxCheck {
            findings: Vec::new(),
            test_depth: usize::from(in_tests),
        };
        check.visit_file(&file);
        Ok(check.findings)
    }

    fn note(&mut self, rule: Rule, what: String) {
        self.findings.push(Finding::new(rule, what));
    }

    fn in_tests(&self) -> bool {
        self.test_depth > 0
    }

    fn short_name(&mut self, kind: &str, ident: &syn::Ident) {
        if !self.in_tests() && ShortNames::is_short(ident) {
            self.note(Rule::ShortName, format!("{kind} `{ident}`"));
        }
    }

    fn unsafe_marker(&mut self, marker: Option<&syn::token::Unsafe>, what: String) {
        if marker.is_some() {
            self.note(Rule::UnsafeCode, what);
        }
    }

    /// Runs `walk` with the test depth raised when `test` is set.
    fn scoped(&mut self, test: bool, walk: impl FnOnce(&mut Self)) {
        self.test_depth += usize::from(test);
        walk(self);
        self.test_depth -= usize::from(test);
    }
}

impl<'ast> Visit<'ast> for SyntaxCheck {
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if let Some(name) = Silencer::name(attr) {
            self.note(Rule::AllowAttribute, format!("#[{name}] attribute"));
        }
        visit::visit_attribute(self, attr);
    }

    fn visit_item(&mut self, node: &'ast syn::Item) {
        if !self.in_tests() && NoStdCheck::brings_std_back(node) {
            self.note(Rule::NoStd, "`extern crate std` outside tests".to_owned());
        }
        visit::visit_item(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        self.scoped(Attributes(&node.attrs).is_cfg_test(), |check| {
            visit::visit_item_mod(check, node);
        });
    }

    fn visit_item_impl(&mut self, node: &'ast syn::ItemImpl) {
        self.unsafe_marker(node.unsafety.as_ref(), "unsafe impl".to_owned());
        self.scoped(Attributes(&node.attrs).is_cfg_test(), |check| {
            visit::visit_item_impl(check, node);
        });
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        let name = &node.sig.ident;
        let attrs = Attributes(&node.attrs);
        let test = attrs.is_test_function() || attrs.is_cfg_test();
        let entry = name == "main" || attrs.is_proc_macro();
        if !entry && !test && !self.in_tests() {
            self.note(Rule::FreeFunction, format!("fn `{name}`"));
        }
        self.scoped(test, |check| visit::visit_item_fn(check, node));
    }

    fn visit_signature(&mut self, node: &'ast syn::Signature) {
        self.unsafe_marker(
            match &node.safety {
                syn::Safety::Unsafe(marker) => Some(marker),
                syn::Safety::Safe(_) | syn::Safety::Default => None,
            },
            format!("unsafe fn `{}`", node.ident),
        );
        self.short_name("fn", &node.ident);
        for input in &node.inputs {
            if let syn::FnArg::Typed(typed) = input {
                if let syn::Pat::Ident(pattern) = typed.pat.as_ref() {
                    if !ShortNames::is_conventional(&pattern.ident)
                        && !ShortNames::is_formatter(&typed.ty)
                    {
                        self.short_name("parameter", &pattern.ident);
                    }
                }
            }
        }
        visit::visit_signature(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast syn::ItemConst) {
        self.note(Rule::Constant, format!("const `{}`", node.ident));
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast syn::ItemStatic) {
        self.note(Rule::Constant, format!("static `{}`", node.ident));
        visit::visit_item_static(self, node);
    }

    fn visit_impl_item_const(&mut self, node: &'ast syn::ImplItemConst) {
        self.note(Rule::Constant, format!("associated const `{}`", node.ident));
        visit::visit_impl_item_const(self, node);
    }

    fn visit_trait_item_const(&mut self, node: &'ast syn::TraitItemConst) {
        self.note(Rule::Constant, format!("associated const `{}`", node.ident));
        visit::visit_trait_item_const(self, node);
    }

    fn visit_expr_unsafe(&mut self, node: &'ast syn::ExprUnsafe) {
        self.note(Rule::UnsafeCode, "unsafe block".to_owned());
        visit::visit_expr_unsafe(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast syn::ItemTrait) {
        self.unsafe_marker(
            node.unsafety.as_ref(),
            format!("unsafe trait `{}`", node.ident),
        );
        self.short_name("trait", &node.ident);
        visit::visit_item_trait(self, node);
    }

    fn visit_item_foreign_mod(&mut self, node: &'ast syn::ItemForeignMod) {
        self.unsafe_marker(node.unsafety.as_ref(), "unsafe extern block".to_owned());
        visit::visit_item_foreign_mod(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast syn::ItemStruct) {
        self.short_name("type", &node.ident);
        self.scoped(Attributes(&node.attrs).is_cfg_test(), |check| {
            visit::visit_item_struct(check, node);
        });
    }

    fn visit_item_enum(&mut self, node: &'ast syn::ItemEnum) {
        self.short_name("type", &node.ident);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_union(&mut self, node: &'ast syn::ItemUnion) {
        self.short_name("type", &node.ident);
        visit::visit_item_union(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast syn::ItemType) {
        self.short_name("type", &node.ident);
        visit::visit_item_type(self, node);
    }

    fn visit_field(&mut self, node: &'ast syn::Field) {
        if let Some(ident) = &node.ident {
            if !ShortNames::is_conventional(ident) {
                self.short_name("field", ident);
            }
        }
        visit::visit_field(self, node);
    }
}
