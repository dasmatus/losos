//! The rewrites. Errors implement `core`'s trait, so a `no_std` crate can
//! hold the bindings, and `PATH::Vec::from_raw_parts(ptr, len, len)` becomes
//! `Box::<[_]>::from_raw(slice_from_raw_parts_mut(ptr, len)).into_vec()`.
//! The canonical ABI hands over exactly `len` elements, so both free the
//! same allocation; only the spelling changes.

/// Generated Rust source, read for `Vec::from_raw_parts` calls.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Lift<'a>(&'a str);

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
mod tests;
