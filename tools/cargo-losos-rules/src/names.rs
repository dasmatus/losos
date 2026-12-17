//! Rule 7, readable names. Kept narrow on purpose: one letter is the only
//! thing it calls unreadable, and the usual loop and point names pass.

/// Which names are too short.
pub(crate) struct ShortNames;

impl ShortNames {
    fn text(ident: &syn::Ident) -> String {
        let text = ident.to_string();
        text.strip_prefix("r#").map_or(text.clone(), str::to_owned)
    }

    /// A one-letter name, such as `a` or `T` (an underscore is not one).
    pub(crate) fn is_short(ident: &syn::Ident) -> bool {
        let text = Self::text(ident);
        let mut chars = text.chars();
        matches!((chars.next(), chars.next()), (Some(only), None) if only.is_alphabetic())
    }

    /// The one-letter names convention allows: counters and coordinates.
    pub(crate) fn is_conventional(ident: &syn::Ident) -> bool {
        matches!(
            Self::text(ident).as_str(),
            "i" | "j" | "k" | "n" | "x" | "y"
        )
    }

    /// A `Formatter`, whose parameter is `f` by the standard library's habit.
    pub(crate) fn is_formatter(ty: &syn::Type) -> bool {
        let syn::Type::Reference(reference) = ty else {
            return false;
        };
        let syn::Type::Path(path) = reference.elem.as_ref() else {
            return false;
        };
        path.path
            .segments
            .last()
            .is_some_and(|last| last.ident == "Formatter")
    }
}
