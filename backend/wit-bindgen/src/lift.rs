//! The rewrites. Errors implement `core`'s trait, so a `no_std` crate can
//! hold the bindings, and `PATH::Vec::from_raw_parts(ptr, len, len)` becomes
//! `Box::<[_]>::from_raw(slice_from_raw_parts_mut(ptr, len)).into_vec()`.
//! The canonical ABI hands over exactly `len` elements, so both free the
//! same allocation; only the spelling changes.

/// Generated Rust source, read for `Vec::from_raw_parts` calls.
pub(crate) struct Lift<'a>(pub(crate) &'a str);

impl Lift<'_> {
    /// The source rewritten.
    pub(crate) fn rewritten(&self) -> String {
        let needle = "Vec::from_raw_parts(";
        let mut out = String::with_capacity(self.0.len());
        let mut rest = self.0;
        while let Some(at) = rest.find(needle) {
            let (before, call) = rest.split_at(at);
            let path_start = Self::path_start(before);
            let open = needle.len();
            let Some((args, used)) = Self::arguments(&call[open..]) else {
                break;
            };
            out.push_str(&before[..path_start]);
            if let [pointer, length, capacity] = args.as_slice() {
                if length == capacity {
                    out.push_str(&Self::boxed(pointer, length));
                    rest = &call[open + used..];
                    continue;
                }
            }
            out.push_str(&before[path_start..]);
            out.push_str(&call[..open + used]);
            rest = &call[open + used..];
        }
        out.push_str(rest);
        out.replace("std::error::Error", "core::error::Error")
    }

    fn boxed(pointer: &str, length: &str) -> String {
        format!(
            "::alloc::boxed::Box::<[_]>::from_raw(::core::ptr::slice_from_raw_parts_mut({pointer}, {length})).into_vec()"
        )
    }

    /// Where the path in front of `Vec::` starts (`_rt::`, `::alloc::vec::`).
    fn path_start(before: &str) -> usize {
        before
            .char_indices()
            .rev()
            .take_while(|(_, letter)| letter.is_alphanumeric() || *letter == '_' || *letter == ':')
            .last()
            .map_or(before.len(), |(index, _)| index)
    }

    /// The call's arguments split at top-level commas, and how many bytes up
    /// to and including the closing parenthesis they took.
    fn arguments(text: &str) -> Option<(Vec<String>, usize)> {
        let mut depth = 0_u32;
        let mut args = Vec::new();
        let mut start = 0;
        for (index, letter) in text.char_indices() {
            match letter {
                '(' | '[' | '{' => depth += 1,
                ')' if depth == 0 => {
                    args.push(text[start..index].trim().to_owned());
                    return Some((args, index + 1));
                }
                ')' | ']' | '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    args.push(text[start..index].trim().to_owned());
                    start = index + 1;
                }
                _ => {}
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::Lift;

    #[test]
    fn same_length_and_capacity_goes_through_a_boxed_slice() {
        let source = "let v = _rt::Vec::from_raw_parts(p.cast(), len3, len3);";
        let expected = "let v = ::alloc::boxed::Box::<[_]>::from_raw(::core::ptr::slice_from_raw_parts_mut(p.cast(), len3)).into_vec();";
        assert_eq!(Lift(source).rewritten(), expected);
    }

    #[test]
    fn an_error_implements_cores_trait() {
        let source = "impl std::error::Error for Refused {}";
        let expected = "impl core::error::Error for Refused {}";
        assert_eq!(Lift(source).rewritten(), expected);
    }

    #[test]
    fn a_different_capacity_is_left_alone() {
        let source = "Vec::from_raw_parts(f(a, b), len, cap) + 1";
        assert_eq!(Lift(source).rewritten(), source);
    }
}
