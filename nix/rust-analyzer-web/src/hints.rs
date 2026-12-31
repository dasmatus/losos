//! Which hints are asked for: the names of parameters and nothing else, so
//! that a diff stays readable.

use ide::{
    AdjustmentHints, AdjustmentHintsMode, Analysis, ClosureReturnTypeHints, DiscriminantHints,
    FileId, GenericParameterHints, ImplicitDropHints, InlayFieldsToResolve, InlayHintsConfig,
    LifetimeElisionHints, RaFixtureConfig, TypeHintsPlacement,
};
use ide_db::line_index::WideEncoding;
use serde_json::{Value, json};

pub(crate) struct Names;

impl Names {
    pub(crate) fn of(analysis: &Analysis, file: FileId) -> Vec<Value> {
        let lines = analysis.file_line_index(file);
        let hints = analysis.inlay_hints(&Self::only(), file, None);
        let (Ok(lines), Ok(hints)) = (lines, hints) else {
            return Vec::new();
        };
        let places = hints.iter().filter_map(|hint| {
            let place = lines.try_line_col(hint.range.start())?;
            let place = lines.to_wide(WideEncoding::Utf16, place)?;
            Some(json!([place.line + 1, place.col, hint.label.to_string()]))
        });
        places.collect()
    }

    fn only() -> InlayHintsConfig<'static> {
        InlayHintsConfig {
            render_colons: true,
            parameter_hints: true,
            max_length: Some(25),
            type_hints: false,
            type_hints_placement: TypeHintsPlacement::Inline,
            parameter_hints_for_missing_arguments: false,
            sized_bound: false,
            discriminant_hints: DiscriminantHints::Never,
            generic_parameter_hints: GenericParameterHints {
                type_hints: false,
                lifetime_hints: false,
                const_hints: false,
            },
            chaining_hints: false,
            lifetime_elision_hints: LifetimeElisionHints::Never,
            closure_return_type_hints: ClosureReturnTypeHints::Never,
            closure_capture_hints: false,
            adjustment_hints: AdjustmentHints::Never,
            adjustment_hints_disable_reborrows: false,
            adjustment_hints_mode: AdjustmentHintsMode::Prefix,
            adjustment_hints_hide_outside_unsafe: false,
            binding_mode_hints: false,
            hide_inferred_type_hints: false,
            hide_named_constructor_hints: false,
            hide_closure_initialization_hints: false,
            hide_closure_parameter_hints: false,
            closure_style: hir::ClosureStyle::ImplFn,
            param_names_for_lifetime_elision_hints: false,
            closing_brace_hints_min_lines: None,
            fields_to_resolve: InlayFieldsToResolve::empty(),
            implicit_drop_hints: ImplicitDropHints::Never,
            implied_dyn_trait_hints: false,
            range_exclusive_hints: false,
            ra_fixture: RaFixtureConfig::default(),
        }
    }
}
